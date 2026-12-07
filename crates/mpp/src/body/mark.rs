use binrw::binrw;
use mapress_core::{
    primitives,
    vector::mark::{self, BlockConfig, MarkId},
};

use crate::{
    bin_types::{BinOption, BinUuid},
    body::{
        color::Color,
        label::Label,
        primitive::{Line, Point, Polygon},
        symbol_ref::SymbolRef,
    },
};

#[binrw]
#[brw(little)]
enum ExternalType {
    #[brw(magic = 0u8)]
    Image(Point),
}

impl From<mark::ExternalType> for ExternalType {
    fn from(value: mark::ExternalType) -> Self {
        match value {
            mark::ExternalType::Image(point) => ExternalType::Image(Point::from(point)),
        }
    }
}

impl From<ExternalType> for mark::ExternalType {
    fn from(value: ExternalType) -> mark::ExternalType {
        match value {
            ExternalType::Image(point) => mark::ExternalType::Image(point.into()),
        }
    }
}

#[binrw]
#[brw(little)]
enum MarkData {
    #[brw(magic = 0u8)]
    Point(MarkPoint),
    #[brw(magic = 1u8)]
    Line(MarkLine),
    #[brw(magic = 2u8)]
    Block(MarkBlock),
    #[brw(magic = 3u8)]
    Label(MarkLabel),
    #[brw(magic = 4u8)]
    External(MarkExternal),
}

impl From<&mark::MarkData> for MarkData {
    fn from(value: &mark::MarkData) -> Self {
        match value {
            mark::MarkData::Block {
                geo,
                symbol,
                config,
                label,
            } => {
                // feel free to panic here!
                let custom_pattern_spawn_point_count = u32::try_from(
                    config
                        .as_ref()
                        .map(|config| config.custom_pattern_spawn_points.len())
                        .unwrap_or_default(),
                )
                .unwrap();

                MarkData::Block(MarkBlock {
                    geo: Polygon::from(geo),
                    symbol: BinOption::from(symbol.as_ref().map(SymbolRef::from)),
                    custom_fill_color: BinOption::from(
                        config
                            .as_ref()
                            .and_then(|config| config.custom_fill_color.map(Color::from)),
                    ),
                    custom_pattern_spawn_point_count,
                    custom_pattern_spawn_points: config
                        .as_ref()
                        .map(|config| {
                            config
                                .custom_pattern_spawn_points
                                .iter()
                                .map(|point| Point::from(*point))
                                .collect::<Vec<Point>>()
                        })
                        .unwrap_or_default(),
                    label: BinOption::from(label.as_ref().map(Label::from)),
                })
            }
            mark::MarkData::External(external) => MarkData::External(MarkExternal {
                id: BinUuid::from(external.id),
                ty: ExternalType::from(external.ty),
            }),
            mark::MarkData::Label(label) => MarkData::Label(MarkLabel {
                label: Label::from(label),
            }),
            mark::MarkData::Line {
                geo, symbol, label, ..
            } => MarkData::Line(MarkLine {
                geo: Line::from(geo),
                symbol: BinOption::from(symbol.as_ref().map(SymbolRef::from)),
                label: BinOption::from(label.as_ref().map(Label::from)),
            }),
            mark::MarkData::Point { geo, symbol, label } => MarkData::Point(MarkPoint {
                geo: Point::from(*geo),
                symbol: BinOption::from(symbol.as_ref().map(SymbolRef::from)),
                label: BinOption::from(label.as_ref().map(Label::from)),
            }),
        }
    }
}

impl From<MarkData> for mark::MarkData {
    fn from(value: MarkData) -> mark::MarkData {
        match value {
            MarkData::Point(mark_point) => mark::MarkData::Point {
                geo: mark_point.geo.into(),
                symbol: mark_point.symbol.map(|symbol| symbol.into()),
                label: mark_point.label.map(|label| label.into()),
            },
            MarkData::Line(mark_line) => mark::MarkData::Line {
                geo: mark_line.geo.into(),
                symbol: mark_line.symbol.map(|symbol| symbol.into()),
                config: None,
                label: mark_line.label.map(|label| label.into()),
            },
            MarkData::Block(mark_block) => mark::MarkData::Block {
                geo: mark_block.geo.into(),
                symbol: mark_block.symbol.map(|symbol| symbol.into()),
                config: if mark_block.custom_fill_color.is_some()
                    || mark_block.custom_pattern_spawn_point_count > 0
                {
                    Some(BlockConfig {
                        custom_fill_color: mark_block.custom_fill_color.map(|color| color.into()),
                        custom_pattern_spawn_points: mark_block
                            .custom_pattern_spawn_points
                            .into_iter()
                            .map(|point| point.into())
                            .collect::<Vec<primitives::Point>>(),
                    })
                } else {
                    None
                },
                label: mark_block.label.map(|label| label.into()),
            },
            MarkData::Label(mark_label) => mark::MarkData::Label(mark_label.label.into()),
            MarkData::External(external) => mark::MarkData::External(mark::External {
                id: external.id.into(),
                ty: external.ty.into(),
            }),
        }
    }
}

#[binrw]
#[brw(little)]
pub(super) struct Mark {
    pub id: MarkId,
    data: MarkData,
}

impl From<&mark::Mark> for Mark {
    fn from(value: &mark::Mark) -> Self {
        Mark {
            id: value.id,
            data: MarkData::from(&value.data),
        }
    }
}

#[cfg(feature = "heap_alloc")]
impl From<&std::sync::Arc<parking_lot::RwLock<mark::Mark>>> for Mark {
    fn from(value: &std::sync::Arc<parking_lot::RwLock<mark::Mark>>) -> Self {
        Mark::from(&*value.read())
    }
}

impl From<Mark> for mark::Mark {
    fn from(value: Mark) -> mark::Mark {
        mark::Mark {
            id: value.id,
            data: value.data.into(),
        }
    }
}

#[cfg(feature = "heap_alloc")]
impl From<Mark> for std::sync::Arc<parking_lot::RwLock<mark::Mark>> {
    fn from(value: Mark) -> std::sync::Arc<parking_lot::RwLock<mark::Mark>> {
        std::sync::Arc::new(parking_lot::RwLock::new(value.into()))
    }
}

#[binrw]
#[brw(little)]
struct MarkBlock {
    geo: Polygon,
    symbol: BinOption<SymbolRef>,
    custom_fill_color: BinOption<Color>,
    custom_pattern_spawn_point_count: u32,
    #[br(count = custom_pattern_spawn_point_count)]
    custom_pattern_spawn_points: Vec<Point>,
    label: BinOption<Label>,
}

#[binrw]
#[brw(little)]
struct MarkExternal {
    id: BinUuid,
    ty: ExternalType,
}

#[binrw]
#[brw(little)]
struct MarkLabel {
    label: Label,
}

#[binrw]
#[brw(little)]
struct MarkLine {
    geo: Line,
    symbol: BinOption<SymbolRef>,
    label: BinOption<Label>,
}

#[binrw]
#[brw(little)]
struct MarkPoint {
    geo: Point,
    symbol: BinOption<SymbolRef>,
    label: BinOption<Label>,
}

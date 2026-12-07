use binrw::{NullString, binrw};
use mapress_core::{
    styles::{label, text},
    vector::mark::{self, LabelConfig},
};
use modular_bitfield::prelude::*;

use crate::{
    bin_types::BinOption,
    body::{
        color::Color,
        font::FontStyle,
        primitive::{Line, Point},
    },
};

#[binrw]
#[brw(little)]
enum LabelAlign {
    #[brw(magic = 0u8)]
    Center,
    #[brw(magic = 1u8)]
    Left(f64),
    #[brw(magic = 2u8)]
    Top(f64),
    #[brw(magic = 3u8)]
    Right(f64),
    #[brw(magic = 4u8)]
    Bottom(f64),
}

impl From<mark::LabelAlign> for LabelAlign {
    fn from(value: mark::LabelAlign) -> Self {
        match value {
            mark::LabelAlign::Center => LabelAlign::Center,
            mark::LabelAlign::Left(margin) => LabelAlign::Left(margin),
            mark::LabelAlign::Top(margin) => LabelAlign::Top(margin),
            mark::LabelAlign::Right(margin) => LabelAlign::Right(margin),
            mark::LabelAlign::Bottom(margin) => LabelAlign::Bottom(margin),
        }
    }
}

impl From<LabelAlign> for mark::LabelAlign {
    fn from(value: LabelAlign) -> mark::LabelAlign {
        match value {
            LabelAlign::Center => mark::LabelAlign::Center,
            LabelAlign::Left(margin) => mark::LabelAlign::Left(margin),
            LabelAlign::Top(margin) => mark::LabelAlign::Top(margin),
            LabelAlign::Right(margin) => mark::LabelAlign::Right(margin),
            LabelAlign::Bottom(margin) => mark::LabelAlign::Bottom(margin),
        }
    }
}

#[binrw]
#[brw(little)]
enum LabelOrientation {
    #[brw(magic = 0u8)]
    Horizontal,
    #[brw(magic = 1u8)]
    Vertical,
}

impl From<mark::LabelOrientation> for LabelOrientation {
    fn from(value: mark::LabelOrientation) -> Self {
        match value {
            mark::LabelOrientation::Horizontal => LabelOrientation::Horizontal,
            mark::LabelOrientation::Vertical => LabelOrientation::Vertical,
        }
    }
}

impl From<LabelOrientation> for mark::LabelOrientation {
    fn from(value: LabelOrientation) -> mark::LabelOrientation {
        match value {
            LabelOrientation::Horizontal => mark::LabelOrientation::Horizontal,
            LabelOrientation::Vertical => mark::LabelOrientation::Vertical,
        }
    }
}

#[binrw]
#[brw(little)]
enum LabelPosition {
    #[brw(magic = 0u8)]
    Align(LabelAlign),
    #[brw(magic = 1u8)]
    Follow { line: Line, rotate: u8 },
    #[brw(magic = 2u8)]
    Static(Point),
}

impl From<&mark::LabelPosition> for LabelPosition {
    fn from(value: &mark::LabelPosition) -> Self {
        match value {
            mark::LabelPosition::Align(label_align) => {
                LabelPosition::Align(LabelAlign::from(*label_align))
            }
            mark::LabelPosition::Follow((line, rotate)) => LabelPosition::Follow {
                line: Line::from(line),
                rotate: if *rotate { 1 } else { 0 },
            },
            mark::LabelPosition::Static(point) => LabelPosition::Static(Point::from(*point)),
        }
    }
}

impl From<LabelPosition> for mark::LabelPosition {
    fn from(value: LabelPosition) -> mark::LabelPosition {
        match value {
            LabelPosition::Align(label_align) => mark::LabelPosition::Align(label_align.into()),
            LabelPosition::Follow { line, rotate } => {
                mark::LabelPosition::Follow((line.into(), rotate > 0))
            }
            LabelPosition::Static(point) => mark::LabelPosition::Static(point.into()),
        }
    }
}

#[binrw]
#[brw(little)]
pub(super) struct Label {
    text: NullString,
    orientation: LabelOrientation,
    position: LabelPosition,
    style: BinOption<LabelStyle>,
    offset: BinOption<Point>,
}

impl From<&mark::Label> for Label {
    fn from(value: &mark::Label) -> Self {
        Label {
            text: NullString::from(value.text.as_str()),
            orientation: LabelOrientation::from(value.orientation),
            position: LabelPosition::from(&value.position),
            style: BinOption::from(value.style.as_ref().map(LabelStyle::from)),
            offset: BinOption::from(
                value
                    .config
                    .as_ref()
                    .and_then(|config| config.offset.map(Point::from)),
            ),
        }
    }
}

#[cfg(feature = "heap_alloc")]
impl From<&std::sync::Arc<parking_lot::RwLock<mark::Label>>> for Label {
    fn from(value: &std::sync::Arc<parking_lot::RwLock<mark::Label>>) -> Self {
        Label::from(&*value.read())
    }
}

impl From<Label> for mark::Label {
    fn from(value: Label) -> mark::Label {
        mark::Label {
            text: value.text.to_string(),
            position: value.position.into(),
            orientation: value.orientation.into(),
            style: value.style.map(|style| style.into()),
            config: if value.offset.is_some() {
                Some(LabelConfig {
                    offset: value.offset.map(|point| point.into()),
                })
            } else {
                None
            },
        }
    }
}

#[cfg(feature = "heap_alloc")]
impl From<Label> for std::sync::Arc<parking_lot::RwLock<mark::Label>> {
    fn from(value: Label) -> std::sync::Arc<parking_lot::RwLock<mark::Label>> {
        std::sync::Arc::new(parking_lot::RwLock::new(value.into()))
    }
}

#[binrw]
#[brw(little)]
struct LabelStyle {
    decoration: TextDecoration,
    fill: Color,
    font: FontStyle,
    letter_spacing: f64,
    stroke: BinOption<Color>,
    stroke_width: f64,
}

impl From<&label::LabelStyle> for LabelStyle {
    fn from(value: &label::LabelStyle) -> Self {
        LabelStyle {
            decoration: TextDecoration::from(&value.decoration),
            fill: Color::from(value.fill),
            font: FontStyle::from(&value.font),
            letter_spacing: value.letter_spacing,
            stroke: BinOption::from(value.stroke.map(Color::from)),
            stroke_width: value.stroke_width,
        }
    }
}

impl From<LabelStyle> for label::LabelStyle {
    fn from(value: LabelStyle) -> label::LabelStyle {
        label::LabelStyle {
            decoration: value.decoration.into(),
            fill: value.fill.into(),
            font: value.font.into(),
            letter_spacing: value.letter_spacing,
            stroke: value.stroke.map(|color| color.into()),
            stroke_width: value.stroke_width,
        }
    }
}

#[bitfield]
#[binrw]
#[brw(little)]
struct TextDecoration {
    line_through: bool,
    overline: bool,
    underline: bool,
    #[skip]
    _reserved: B5,
}

impl From<&text::TextDecoration> for TextDecoration {
    fn from(value: &text::TextDecoration) -> Self {
        TextDecoration::new()
            .with_line_through(value.line_through)
            .with_overline(value.overline)
            .with_underline(value.underline)
    }
}

impl From<TextDecoration> for text::TextDecoration {
    fn from(value: TextDecoration) -> text::TextDecoration {
        text::TextDecoration {
            line_through: value.line_through(),
            overline: value.overline(),
            underline: value.underline(),
        }
    }
}

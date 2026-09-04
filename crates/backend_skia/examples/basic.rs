use image::{ExtendedColorType, save_buffer};
use mapress_backend_skia::{BackendTrait, SkiaBackend};
use mapress_cartographer::cartographer::Cartographer;
use mapress_core::{
    document::Document,
    layer::{Layer, LayerData},
    primitives::{Line, Point, Polygon, Rect},
    raster::{
        gradient::{Gradient, GradientFormula},
        palette::{Palette, PaletteStop, PaletteStopPattern},
    },
    resource_manager::ResourceManager,
    styles::{
        color::Color,
        fill::Fill,
        label::{LabelAlign, LabelStyle},
        pattern::Pattern,
        stroke::Stroke,
    },
    vector::{
        mark::{Label, LabelPosition, Mark, MarkData},
        symbol::{
            BlockElement, LineElement, PointElement, Symbol, SymbolRef, SymbolSet, SymbolStyle,
        },
    },
};
use mapress_resources::Resources;

fn main() {
    env_logger::init();

    let mut doc = Document::default();
    doc.size = (400, 400);

    let mut symbol_set = SymbolSet::default();
    symbol_set.data.insert(
        0,
        Symbol {
            id: 0,
            desc: "test point".to_owned(),
            long_desc: None,
            style: SymbolStyle::Point {
                elements: vec![PointElement {
                    pattern: Pattern::Svg {
                        source: (r#"
                <svg xmlns="http://www.w3.org/2000/svg" width="48" height="48"
                version="1.1" viewBox="0 0 48 48">
                    <circle cx="24" cy="24" r="10" style="fill:#ffffff;
                    fill-opacity:1;stroke:#000000;stroke-width:2"/>
                </svg>"#)
                            .to_string(),
                        pivot: Point::default(),
                        width: 48.0,
                        height: 48.0,
                    },
                }],
            },
            label_style: LabelStyle {
                fill: Color::new_rgb(0, 0, 0),
                ..Default::default()
            },
        },
    );
    symbol_set.data.insert(
        1,
        Symbol {
            id: 1,
            desc: "test line".to_owned(),
            long_desc: None,
            style: SymbolStyle::Line {
                elements: vec![LineElement {
                    // dash_array: vec![4.0, 2.0],
                    // dash_offset: 0.0,
                    fill: Some(Fill::Color(Color::new_rgb(255, 122, 0))),
                    stroke: Some(Stroke::Color(Color::new_rgb(0, 122, 255))),
                    stroke_width: 2.0,
                    width: 4.0,
                    ..Default::default()
                }],
            },
            label_style: LabelStyle {
                fill: Color::new_rgb(0, 0, 0),
                ..Default::default()
            },
        },
    );
    symbol_set.data.insert(
        2,
        Symbol {
            id: 2,
            desc: "test block".to_owned(),
            long_desc: None,
            style: SymbolStyle::Block {
                elements: vec![BlockElement {
                    fill: Some(Fill::Color(Color::new_rgb(0, 188, 0))),
                    // fill: None,
                    stroke: vec![LineElement {
                        fill: Some(Fill::Color(Color::new_rgb(0, 90, 0))),
                        ..Default::default()
                    }],
                    ..Default::default()
                }],
            },
            label_style: LabelStyle {
                fill: Color::new_rgb(0, 0, 0),
                ..Default::default()
            },
        },
    );

    let mut palette = Palette::default();
    palette.add_stop(PaletteStop {
        max: 0.0,
        pattern: PaletteStopPattern::Color(Color::new_rgb(30, 144, 255)),
        border: Some(Color::new_rgb(130, 10, 10)),
    });
    palette.add_stop(PaletteStop {
        max: 1.0,
        pattern: PaletteStopPattern::Gradient(Gradient {
            max: 1.0,
            min: 0.0,
            from: Color::new_rgb(255, 255, 255),
            to: Color::new_rgb(0, 0, 0),
            formula: GradientFormula::Linear,
        }),
        border: None,
    });
    // palette.add_stop(PaletteStop {
    //     max: 0.0,
    //     pattern: PaletteStopPattern::Color(Color::new_rgb(30, 144, 255)),
    //     border: None,
    // });
    // palette.add_stop(PaletteStop {
    //     max: 0.5,
    //     pattern: PaletteStopPattern::Color(Color::new_rgb(0, 100, 0)),
    //     border: None,
    // });
    // palette.add_stop(PaletteStop {
    //     max: 1.0,
    //     pattern: PaletteStopPattern::Color(Color::new_rgb(12, 2, 25)),
    //     border: None,
    // });

    let mut layer = Layer::new_raster(0, 400, 400);
    if let LayerData::Raster(data) = &mut layer.data {
        data.palette = Some(palette.id);
    }
    doc.layers.insert(0, layer);

    let mut layer = Layer::new_vector(1);
    if let LayerData::Vector(data) = &mut layer.data {
        // data.marks.insert(
        //     0,
        //     Mark {
        //         id: 0,
        //         data: MarkData::Point {
        //             geo: Point::new(20.0, 20.0),
        //             symbol: Some(SymbolRef::new(symbol_set.id, 0)),
        //             label: Some(Label {
        //                 text: "Test".to_owned(),
        //                 position: LabelPosition::Align(LabelAlign::Bottom, -4.0),
        //                 style: None,
        //                 config: None,
        //             }),
        //         },
        //     },
        // );
        // data.marks.insert(
        //     1,
        //     Mark {
        //         id: 1,
        //         data: MarkData::Point {
        //             geo: Point::new(100.0, 100.0),
        //             symbol: Some(SymbolRef::new(symbol_set.id, 0)),
        //             label: Some(Label {
        //                 text: "Test1".to_owned(),
        //                 position: LabelPosition::Align(LabelAlign::Top, -12.0),
        //                 style: None,
        //                 config: None,
        //             }),
        //         },
        //     },
        // );
        // data.marks.insert(
        //     2,
        //     Mark {
        //         id: 2,
        //         data: MarkData::Point {
        //             geo: Point::new(120.0, 300.0),
        //             symbol: Some(SymbolRef::new(symbol_set.id, 0)),
        //             label: Some(Label {
        //                 text: "Test2".to_owned(),
        //                 position: LabelPosition::Align(LabelAlign::Right, 4.0),
        //                 style: None,
        //                 config: None,
        //             }),
        //         },
        //     },
        // );
        // data.marks.insert(
        //     3,
        //     Mark {
        //         id: 3,
        //         data: MarkData::Point {
        //             geo: Point::new(230.0, 120.0),
        //             symbol: Some(SymbolRef::new(symbol_set.id, 0)),
        //             label: Some(Label {
        //                 text: "Test3".to_owned(),
        //                 position: LabelPosition::Align(LabelAlign::Left, 0.0),
        //                 style: None,
        //                 config: None,
        //             }),
        //         },
        //     },
        // );
        data.marks.insert(
            3,
            Mark {
                id: 3,
                data: MarkData::Label(Label {
                    text: "text".to_owned(),
                    position: LabelPosition::Static(Point::new(100.0, 100.0)),
                    style: Some(LabelStyle {
                        fill: Color::new_rgb(0, 0, 0),
                        ..Default::default()
                    }),
                    config: None,
                }),
            },
        );
        data.marks.insert(
            4,
            Mark {
                id: 4,
                data: MarkData::Line {
                    geo: vec![
                        (10.0, 20.0),
                        (15.0, 27.0),
                        (105.0, 27.0),
                        (25.0, 127.0),
                        (105.0, 288.0),
                    ]
                    .into(),
                    symbol: Some(SymbolRef::new(symbol_set.id, 1)),
                    config: None,
                    label: Some(Label {
                        text: "Test2 Test2 Test2 Test2 Test2 Test2 ".to_owned(),
                        position: LabelPosition::Follow((
                            vec![
                                (10.0, 20.0),
                                (15.0, 27.0),
                                (105.0, 27.0),
                                (25.0, 127.0),
                                (105.0, 288.0),
                            ]
                            .into(),
                            false,
                        )),
                        style: None,
                        config: None,
                    }),
                },
            },
        );
        // data.marks.insert(
        //     3,
        //     Mark {
        //         id: 3,
        //         data: MarkData::Line {
        //             geo: vec![(0.0, 50.0), (150.0, 47.0)].into(),
        //             symbol: Some(SymbolRef::new(symbol_set.id, 1)),
        //             config: None,
        //             label: None,
        //         },
        //     },
        // );
        data.marks.insert(
            5,
            Mark {
                id: 5,
                data: MarkData::Block {
                    geo: Polygon::new(
                        vec![(10.0, 10.0), (370.0, 10.0), (370.0, 270.0), (10.0, 327.0)].into(),
                        vec![
                            vec![
                                (100.0, 100.0),
                                (120.0, 100.0),
                                (120.0, 170.0),
                                (100.0, 127.0),
                            ]
                            .into(),
                        ],
                    ),
                    symbol: Some(SymbolRef::new(symbol_set.id, 2)),
                    config: None,
                    label: Some(Label {
                        text: "Test2".to_owned(),
                        position: LabelPosition::Align(LabelAlign::Center),
                        style: None,
                        config: None,
                    }),
                },
            },
        );
    }
    doc.layers.insert(1, layer);

    let mut resources = Resources::default();
    resources.add_symbol_set(symbol_set);
    resources.add_palette(palette);

    let backend = SkiaBackend::new(400, 400);
    let mut cartographer = Cartographer::new(backend);
    // cartographer.backend().set_pivot(200.0, 200.0);
    // cartographer.backend().scale(8.0);
    cartographer.draw(&doc, &ResourceManager::default(), &resources);

    let data = cartographer
        .backend()
        .snapshot(Some(Rect::new(
            Point::new(0.0, 0.0),
            Point::new(400.0, 400.0),
        )))
        .unwrap();

    // log::debug!("bbox 0 {:?}", cartographer.bounding_box([0]));
    // log::debug!("bbox 1 {:?}", cartographer.bounding_box([1]));
    // log::debug!("bbox 01 {:?}", cartographer.bounding_box([0, 1]));

    save_buffer("test.png", &data, 400, 400, ExtendedColorType::Rgba8).unwrap();
}

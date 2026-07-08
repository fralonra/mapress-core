use image::{ExtendedColorType, save_buffer};
use mapress_backend_skia::{BackendTrait, SkiaBackend};
use mapress_cartographer::{
    cartographer::Cartographer,
    ir::{PointNode, PointStyle},
    resources::Resources,
};
use mapress_core::{
    document::Document,
    layer::{Layer, LayerData, RasterLayer},
    primitives::Point,
    raster::{
        gradient::{Gradient, GradientFormula},
        palette::{Palette, PaletteStop, PaletteStopPattern},
    },
    styles::{color::Color, label::LabelStyle, pattern::Pattern},
    vector::{
        mark::{Mark, MarkData},
        symbol::{PointElement, Symbol, SymbolCollection, SymbolRef, SymbolSet, SymbolStyle},
    },
};

fn main() {
    env_logger::init();

    let mut doc = Document::default();
    doc.size = (400, 400);

    let mut symbol_set = SymbolSet::default();
    symbol_set.data.insert(
        0,
        Symbol {
            id: 0,
            desc: "test".to_owned(),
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
            label_style: LabelStyle::default(),
        },
    );

    let mut palette = Palette::default();
    palette.add_stop(PaletteStop {
        max: 0.0,
        pattern: PaletteStopPattern::Color(Color::new_rgb(30, 144, 255)),
        border: None,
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
        data.marks.insert(
            0,
            Mark {
                id: 0,
                data: MarkData::Point {
                    geo: Point::new(200.0, 200.0),
                    symbol: Some(SymbolRef::new(symbol_set.id, 0)),
                    label: None,
                },
            },
        );
        data.marks.insert(
            1,
            Mark {
                id: 1,
                data: MarkData::Point {
                    geo: Point::new(0.0, 0.0),
                    symbol: Some(SymbolRef::new(symbol_set.id, 0)),
                    label: None,
                },
            },
        );
    }
    doc.layers.insert(1, layer);

    let mut resources = Resources::default();
    resources.add_symbol_set(symbol_set);
    resources.add_palette(palette);

    let backend = SkiaBackend::new(400, 400);
    // backend.render(&mapress_cartographer::ir::RenderNode::Point(PointNode {
    //     position: Point::new(50.0, 50.0),
    //     style: PointStyle {
    //         pattern: Pattern::Svg {
    //             source: (r#"
    //             <svg xmlns="http://www.w3.org/2000/svg" width="48" height="48"
    //             version="1.1" viewBox="0 0 48 48">
    //                 <circle cx="24" cy="24" r="10" style="fill:#ffffff;
    //                 fill-opacity:1;stroke:#000000;stroke-width:2"/>
    //             </svg>"#)
    //                 .to_string(),
    //             pivot: Point::default(),
    //             width: 48.0,
    //             height: 48.0,
    //         },
    //     },
    // }));
    // backend.test();
    let mut cartographer = Cartographer::new(backend);
    cartographer.draw(&doc, &resources);
    // cartographer.render();

    // let data = backend.snapshot(None).unwrap();
    let data = cartographer.backend().snapshot(None).unwrap();

    log::debug!("bbox 0 {:?}", cartographer.bounding_box([0]));
    log::debug!("bbox 1 {:?}", cartographer.bounding_box([1]));
    log::debug!("bbox 01 {:?}", cartographer.bounding_box([0, 1]));

    save_buffer("test.png", &data, 400, 400, ExtendedColorType::Rgba8).unwrap();
}

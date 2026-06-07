use image::{ExtendedColorType, save_buffer};
use mapress_backend_skia::{BackendTrait, SkiaBackend};
use mapress_cartographer::{cartographer::Cartographer, resources::Resources};
use mapress_core::{
    document::Document,
    layer::{Layer, LayerData, RasterLayer},
    raster::{
        gradient::{Gradient, GradientFormula},
        palette::{Palette, PaletteStop, PaletteStopPattern},
    },
    styles::color::Color,
    vector::symbol::SymbolCollection,
};

fn main() {
    env_logger::init();

    let mut doc = Document::default();
    doc.size = (400, 400);

    let mut layer = Layer::new_raster(0, 400, 400);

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

    if let LayerData::Raster(data) = &mut layer.data {
        data.palette = Some(palette.id);
    }

    doc.layers.insert(0, layer);

    let mut resources = Resources::default();
    resources.add_palette(palette);

    let backend = SkiaBackend::new(400, 400);
    // backend.test();
    let mut cartographer = Cartographer::new(backend);
    cartographer.draw(&doc, &resources);
    cartographer.render();

    let data = cartographer.backend().snapshot(None).unwrap();

    save_buffer("test.png", &data, 400, 400, ExtendedColorType::Rgba8).unwrap();
}

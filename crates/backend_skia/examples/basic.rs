use image::{ExtendedColorType, save_buffer};
use mapress_backend_skia::{BackendTrait, SkiaBackend};
use mapress_cartographer::cartographer::Cartographer;
use mapress_core::{
    document::Document,
    layer::{Layer, RasterLayer},
    vector::symbol::SymbolCollection,
};

fn main() {
    env_logger::init();

    let mut doc = Document::default();
    doc.size = (400, 400);

    doc.layers.insert(0, Layer::new_raster(0, 400, 400));

    let backend = SkiaBackend::new(400, 400);
    // backend.test();
    let mut cartographer = Cartographer::new(backend);
    cartographer.draw(&doc, &SymbolCollection::default());
    cartographer.render();

    let data = cartographer.backend().snapshot(None).unwrap();

    save_buffer("test.png", &data, 400, 400, ExtendedColorType::Rgba8).unwrap();
}

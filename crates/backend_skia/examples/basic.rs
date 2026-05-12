use image::{ExtendedColorType, save_buffer};
use mapress_backend_skia::{BackendTrait, SkiaBackend};

fn main() {
    let backend = SkiaBackend::new(500, 500);
    backend.test();
    let data = backend.snapshot(None).unwrap();

    save_buffer("test.png", &data, 500, 500, ExtendedColorType::Rgba8).unwrap();
}

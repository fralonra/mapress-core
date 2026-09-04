use std::{fs::File, io::BufReader, path::PathBuf};

use binrw::{BinRead, BinWriterExt, binrw};
use image::{ExtendedColorType, save_buffer};
use mapress_backend_skia::{BackendTrait, SkiaBackend};
use mapress_cartographer::cartographer::Cartographer;
use mapress_core::{
    document::Document,
    layer::{Layer, LayerData},
    primitives::{Point, Rect},
    project::Project,
    resource_manager::{ImageResource, ResourceManager},
    vector::mark::{External, ExternalType, Mark},
};
use mapress_mpp::{EXTERNAL_IMAGE_EXT, MppPacker, read_from_file};
use mapress_resources::Resources;
use uuid::Uuid;

struct F {}

struct I {}

impl From<F> for I {
    fn from(value: F) -> Self {
        I {}
    }
}

#[binrw]
#[derive(Debug)]
enum Test {
    #[brw(magic = 1u8)]
    A(u32),
    #[brw(magic = 2u8)]
    B(u32),
}

#[binrw]
#[derive(Debug)]
struct Wrapper {
    data: Test,
    data2: Test,
}

fn main() {
    // env_logger::init();

    // let f = F {};
    // let i: I = f.into();

    let mut resource = ResourceManager::default();

    let external_id = Uuid::new_v4();

    let img = image::open("1.png").unwrap();
    // let img = image::open(format!("{}.{EXTERNAL_IMAGE_EXT}", external_id)).unwrap();

    let image = ImageResource {
        width: img.width(),
        height: img.height(),
        buffer: Box::new(img.into_bytes()),
    };

    resource.load_external_image(external_id, image);

    let mut project = Project::default();

    let mut document = Document::default();
    document.size = (400, 400);

    // let layer = Layer::new_raster(0, document.size.0, document.size.1);
    // document.layers.insert(0, layer);

    let mut layer = Layer::new_vector(0);
    if let LayerData::Vector(data) = &mut layer.data {
        data.marks.insert(
            0,
            Mark::new_external(
                0,
                External {
                    id: external_id,
                    ty: ExternalType::Image(Point::new(0.0, 0.0)),
                },
            ),
        );
    }

    document.layers.insert(0, layer);

    project.documents.push(document);

    let path = PathBuf::from("test.mpp");

    let packer = MppPacker::from_project(&project)
        .with_resource(&resource)
        .write_to_file(&path)
        .unwrap();
    // write_to_file(&project, path).unwrap();

    // let data = Wrapper {
    //     data: Test::A(0),
    //     data2: Test::B(1),
    // };

    // let path = PathBuf::from("test.bin");
    // let mut file = File::create(&path).unwrap();
    // file.write_le(&data).unwrap();

    // let file = File::open(&path).unwrap();
    // let mut reader = BufReader::new(file);

    // let data = Wrapper::read_le(&mut reader).unwrap();
    // log::debug!("{data:?}");

    let (project, resource) = read_from_file(&path).unwrap();

    let backend = SkiaBackend::new(400, 400);
    let mut cartographer = Cartographer::new(backend);
    // cartographer.backend().set_pivot(200.0, 200.0);
    // cartographer.backend().scale(8.0);
    cartographer.draw(&project.documents[0], &resource, &Resources::default());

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

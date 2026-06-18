use libnoise::{Generator, Source};
use mapress_raster::palette::PaletteId;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct RasterLayer {
    pub palette: Option<PaletteId>,
    pub data: Vec<f64>,
}

impl RasterLayer {
    pub fn new(width: u16, height: u16) -> Self {
        let mut data = vec![0.0; (width as usize) * (height as usize)];

        // let generator = Source::simplex(42)
        //     .fbm(5, 0.013, 2.0, 0.5) // apply fractal brownian motion
        //     .blend(
        //         // apply blending...
        //         Source::worley(43).scale([0.05, 0.05]), // ...with scaled worley noise
        //         Source::worley(44).scale([0.02, 0.02]),
        //     ) // ...controlled by other worley noise
        //     .lambda(|f| (f * 2.0).sin() * 0.3 + f * 0.7); // apply a closure to the noise

        // for x in 0..width {
        //     for y in 0..height {
        //         data[x as usize + y as usize * width as usize] =
        //             generator.sample([x as f64, y as f64]);
        //     }
        // }

        RasterLayer {
            palette: None,
            data,
        }
    }
}

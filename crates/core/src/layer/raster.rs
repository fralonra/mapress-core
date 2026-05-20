use libnoise::{Generator, Source};
use mapress_raster::palette::Palette;
use noise::{
    NoiseFn, Perlin, core::perlin::perlin_2d, permutationtable::PermutationTable,
    utils::PlaneMapBuilder,
};

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct RasterLayer {
    pub palette: Palette,
    pub data: Vec<f64>,
}

impl RasterLayer {
    pub fn new(width: u16, height: u16) -> Self {
        let mut data = vec![0.0; (width as usize) * (height as usize)];

        // let hasher = PermutationTable::new(0);
        // let map = &PlaneMapBuilder::new_fn(|point| perlin_2d(point.into(), &hasher))
        //     .set_size(width as usize, height as usize)
        //     .set_x_bounds(-5.0, 5.0)
        //     .set_y_bounds(-5.0, 5.0)
        //     .build();

        let generator = Source::simplex(42)
            .fbm(5, 0.013, 2.0, 0.5) // apply fractal brownian motion
            .blend(
                // apply blending...
                Source::worley(43).scale([0.05, 0.05]), // ...with scaled worley noise
                Source::worley(44).scale([0.02, 0.02]),
            ) // ...controlled by other worley noise
            .lambda(|f| (f * 2.0).sin() * 0.3 + f * 0.7); // apply a closure to the noise

        // let perlin = Perlin::new(1);
        for x in 0..width {
            for y in 0..height {
                // data[(x + y * width) as usize] = map.get_value(x as usize, y as usize);
                // data[(x + y * width) as usize] = perlin.get([x as f64, y as f64]);
                data[x as usize + y as usize * width as usize] =
                    generator.sample([(x / 5) as f64, (y / 5) as f64]);
            }
        }

        RasterLayer {
            palette: Palette::default(),
            data,
        }
    }
}

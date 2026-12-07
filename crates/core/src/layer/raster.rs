use mapress_raster::palette::PaletteId;

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct RasterLayer {
    pub palette: Option<PaletteId>,
    pub data: Vec<f64>,
}

impl RasterLayer {
    pub fn new(width: u16, height: u16) -> Self {
        let data = vec![0.0; (width as usize) * (height as usize)];

        RasterLayer {
            palette: None,
            data,
        }
    }
}

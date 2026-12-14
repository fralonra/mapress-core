use defaulted::Defaulted;
use mapress_styles::color::Color;
use uuid::Uuid;

pub type PaletteId = Uuid;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum Band {
    Color(Color),
    // Gradient(Gradient),
}

impl Default for Band {
    fn default() -> Self {
        Band::Color(Color::default())
    }
}

#[derive(Debug, Default, Defaulted, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct IsoLine {
    pub value: f64,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub stroke: Option<Color>,
}

impl PartialOrd for IsoLine {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for IsoLine {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.value.total_cmp(&other.value)
    }
}

impl Eq for IsoLine {}

#[derive(Debug)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct Palette {
    pub id: PaletteId,
    pub name: String,
    pub desc: String,

    bands: Vec<Band>,
    isos: Vec<IsoLine>,
}

impl Default for Palette {
    fn default() -> Self {
        Palette {
            id: PaletteId::new_v4(),
            name: String::default(),
            desc: String::default(),
            bands: vec![Band::default()],
            isos: vec![],
        }
    }
}

impl Palette {
    pub fn add_iso(&mut self, value: f64, stroke: Option<Color>) -> usize {
        let iso = IsoLine { value, stroke };
        let index = match self.isos.binary_search(&iso) {
            Ok(i) => i,
            Err(i) => i,
        };

        self.bands.insert(index + 1, self.bands[index].clone());
        self.isos.insert(index, iso);
        index
    }

    pub fn clear_isos(&mut self) {
        self.bands.truncate(1);
        self.isos.clear();
    }

    pub fn get_bands(&self) -> impl Iterator<Item = &Band> {
        self.bands.iter()
    }

    pub fn get_color(&self, value: f64) -> Color {
        let index = self.isos.partition_point(|iso| iso.value <= value);

        let Some(band) = self.bands.get(index) else {
            unreachable!()
        };

        match band {
            Band::Color(color) => *color,
            // Band::Gradient(gradient) => gradient.evaluate(value).unwrap_or_default(),
        }
    }

    pub fn get_contours(&self) -> impl Iterator<Item = (f64, Color)> {
        self.isos
            .iter()
            .filter(|iso| iso.stroke.is_some())
            .map(|iso| (iso.value, iso.stroke.unwrap()))
    }

    pub fn get_isos(&self) -> impl Iterator<Item = &IsoLine> {
        self.isos.iter()
    }

    pub fn remove_iso(&mut self, value: f64) -> bool {
        let Ok(index) = self
            .isos
            .binary_search_by(|iso| value.total_cmp(&iso.value))
        else {
            return false;
        };

        self.bands.remove(index + 1);
        self.isos.remove(index);
        true
    }

    pub fn set_band(&mut self, index: usize, pattern: Band) -> bool {
        let Some(band) = self.bands.get_mut(index) else {
            return false;
        };

        *band = pattern;
        true
    }

    pub fn set_iso_stroke(&mut self, index: usize, stroke: Option<Color>) -> bool {
        let Some(iso) = self.isos.get_mut(index) else {
            return false;
        };

        iso.stroke = stroke;
        true
    }

    pub fn set_iso_value(&mut self, index: usize, value: f64) -> bool {
        let Some(iso) = self.isos.get_mut(index) else {
            return false;
        };

        iso.value = value;
        true
    }
}

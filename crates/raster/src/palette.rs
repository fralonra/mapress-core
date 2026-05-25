use std::collections::BTreeSet;

use mapress_styles::color::Color;
use uuid::Uuid;

pub type PaletteId = Uuid;

#[derive(Debug, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct Palette {
    pub id: PaletteId,
    pub name: String,
    pub desc: String,

    pub stops: BTreeSet<PaletteStop>,
}

impl Default for Palette {
    fn default() -> Self {
        let id = Uuid::new_v4();

        let mut stops = BTreeSet::new();
        stops.insert(PaletteStop::default());

        Palette {
            id,
            name: String::default(),
            desc: String::default(),
            stops,
        }
    }
}

impl Palette {
    pub fn add_stop(&mut self, stop: PaletteStop) {
        self.stops.replace(stop);
    }

    pub fn get_color(&self, value: f64) -> Option<&Color> {
        self.stops
            .iter()
            .find(|stop| value <= stop.max)
            .map(|stop| &stop.color)
    }

    pub fn remove_stop(&mut self, stop: &PaletteStop) {
        self.stops.remove(stop);
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct PaletteStop {
    pub max: f64,
    pub color: Color,
    pub border: Option<Color>,
}

impl PartialOrd for PaletteStop {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.max.partial_cmp(&other.max)
    }
}

impl Ord for PaletteStop {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.max
            .partial_cmp(&other.max)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl Eq for PaletteStop {}

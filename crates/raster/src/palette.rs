use std::collections::BTreeSet;

use mapress_styles::color::Color;
use uuid::Uuid;

use crate::gradient::Gradient;

#[cfg(not(feature = "heap_alloc"))]
type PaletteStopItem = PaletteStop;
#[cfg(feature = "heap_alloc")]
type PaletteStopItem = std::sync::Arc<PaletteStop>;

pub type PaletteId = Uuid;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum PaletteStopPattern {
    Color(Color),
    Gradient(Gradient),
}

impl Default for PaletteStopPattern {
    fn default() -> Self {
        PaletteStopPattern::Color(Color::default())
    }
}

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

    pub stops: BTreeSet<PaletteStopItem>,
}

impl Default for Palette {
    fn default() -> Self {
        Palette {
            id: PaletteId::new_v4(),
            name: String::default(),
            desc: String::default(),
            stops: BTreeSet::default(),
        }
    }
}

impl Palette {
    pub fn add_stop(&mut self, stop: PaletteStop) {
        #[cfg(not(feature = "heap_alloc"))]
        self.stops.replace(stop);
        #[cfg(feature = "heap_alloc")]
        self.stops.replace(std::sync::Arc::new(stop));
    }

    pub fn get_color(&self, value: f64) -> Option<Color> {
        self.stops
            .iter()
            .find(|stop| value < stop.max)
            .map(|stop| match &stop.pattern {
                PaletteStopPattern::Color(color) => color.clone(),
                PaletteStopPattern::Gradient(gradient) => {
                    gradient.evaluate(value).unwrap_or_default()
                }
            })
    }

    pub fn get_contours(&self) -> impl Iterator<Item = (f64, Color)> {
        self.stops
            .iter()
            .filter(|stop| stop.border.is_some())
            .map(|stop| (stop.max, stop.border.clone().unwrap()))
            .into_iter()
    }

    pub fn remove_stop(&mut self, stop: &PaletteStopItem) {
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
    pub pattern: PaletteStopPattern,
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

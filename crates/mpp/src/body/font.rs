use binrw::{NullString, binrw};
use mapress_core::styles::font;

#[binrw]
#[brw(little)]
enum FontSlant {
    #[brw(magic = 0u8)]
    Italic,
    #[brw(magic = 1u8)]
    Normal,
    #[brw(magic = 2u8)]
    Oblique,
}

impl From<font::FontSlant> for FontSlant {
    fn from(value: font::FontSlant) -> Self {
        match value {
            font::FontSlant::Italic => FontSlant::Italic,
            font::FontSlant::Normal => FontSlant::Normal,
            font::FontSlant::Oblique => FontSlant::Oblique,
        }
    }
}

impl From<FontSlant> for font::FontSlant {
    fn from(value: FontSlant) -> font::FontSlant {
        match value {
            FontSlant::Italic => font::FontSlant::Italic,
            FontSlant::Normal => font::FontSlant::Normal,
            FontSlant::Oblique => font::FontSlant::Oblique,
        }
    }
}

#[binrw]
#[brw(little)]
enum FontWeight {
    #[brw(magic = 0u8)]
    Bold,
    #[brw(magic = 1u8)]
    Normal,
    #[brw(magic = 2u8)]
    Thin,
}

impl From<font::FontWeight> for FontWeight {
    fn from(value: font::FontWeight) -> Self {
        match value {
            font::FontWeight::Bold => FontWeight::Bold,
            font::FontWeight::Normal => FontWeight::Normal,
            font::FontWeight::Thin => FontWeight::Thin,
        }
    }
}

impl From<FontWeight> for font::FontWeight {
    fn from(value: FontWeight) -> font::FontWeight {
        match value {
            FontWeight::Bold => font::FontWeight::Bold,
            FontWeight::Normal => font::FontWeight::Normal,
            FontWeight::Thin => font::FontWeight::Thin,
        }
    }
}

#[binrw]
#[brw(little)]
pub(super) struct FontStyle {
    family: NullString,
    size: f64,
    slant: FontSlant,
    weight: FontWeight,
}

impl From<&font::FontStyle> for FontStyle {
    fn from(value: &font::FontStyle) -> Self {
        FontStyle {
            family: NullString::from(value.family.as_str()),
            size: value.size,
            slant: FontSlant::from(value.slant),
            weight: FontWeight::from(value.weight),
        }
    }
}

impl From<FontStyle> for font::FontStyle {
    fn from(value: FontStyle) -> font::FontStyle {
        font::FontStyle {
            family: value.family.to_string(),
            size: value.size,
            slant: value.slant.into(),
            weight: value.weight.into(),
        }
    }
}

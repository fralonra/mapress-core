use binrw::binrw;
use mapress_core::styles::color;

#[binrw]
#[brw(little)]
pub(super) struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

impl From<color::Color> for Color {
    fn from(value: color::Color) -> Self {
        Color {
            r: value.r,
            g: value.g,
            b: value.b,
            a: value.a,
        }
    }
}

impl From<Color> for color::Color {
    fn from(value: Color) -> color::Color {
        color::Color {
            r: value.r,
            g: value.g,
            b: value.b,
            a: value.a,
        }
    }
}

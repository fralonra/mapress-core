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

impl Into<color::Color> for Color {
    fn into(self) -> color::Color {
        color::Color {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }
}

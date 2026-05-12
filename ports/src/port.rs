pub trait Port {
    type Format;

    fn from(src: &Self::Format);

    fn to() -> Self::Format;
}

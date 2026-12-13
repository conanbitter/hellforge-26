#[derive(Debug, Clone, Copy, PartialEq, zerocopy::IntoBytes, zerocopy::Immutable)]
pub struct Color(pub u16);

const fn reduce_bits(channel: u8) -> u16 {
    let res = (channel as u16 * 249 + 1014) >> 11; // (c*31+127)/255
    if res > 31 { 31 } else { res }
}

impl Color {
    pub const TRANSPARENT: Color = Color(1 << 15);
    pub const BLACK: Color = Color(0);
    pub const WHITE: Color = Color::from_rgba(255, 255, 255, 255);

    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        if a == 0 {
            Color::TRANSPARENT
        } else {
            let r = reduce_bits(r);
            let g = reduce_bits(g);
            let b = reduce_bits(b);
            Color(r << 10 | g << 5 | b)
        }
    }

    pub fn is_transparent(self) -> bool {
        self == Color::TRANSPARENT
    }
}

impl Default for Color {
    fn default() -> Self {
        Color::BLACK
    }
}

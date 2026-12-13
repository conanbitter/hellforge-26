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
    pub const SIGNATURE_BLUE: Color = Color::from_rgba(58, 90, 115, 255);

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

    pub const fn to_rgba(self) -> (f32, f32, f32, f32) {
        if self.is_transparent() {
            (0.0, 0.0, 0.0, 0.0)
        } else {
            let r = (self.0 >> 10) & 31;
            let g = (self.0 >> 5) & 31;
            let b = self.0 & 31;

            (r as f32 / 31.0, g as f32 / 31.0, b as f32 / 31.0, 1.0)
        }
    }

    pub const fn is_transparent(self) -> bool {
        self.0 >> 15 == 1
    }
}

impl Default for Color {
    fn default() -> Self {
        Color::BLACK
    }
}

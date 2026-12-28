use std::ops::Mul;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, zerocopy::IntoBytes, zerocopy::Immutable)]
#[repr(transparent)]
pub struct Color(u16);

const fn reduce_bits(channel: u8) -> u16 {
    (channel as u16 * 31 + 127) / 255
}

impl Color {
    pub const TRANSPARENT: Color = Color(1 << 15);
    pub const BLACK: Color = Color(0);
    pub const WHITE: Color = Color::from_rgba(255, 255, 255, 255);
    pub const RED: Color = Color::from_rgba(255, 0, 0, 255);
    pub const GREEN: Color = Color::from_rgba(0, 255, 0, 255);
    pub const BLUE: Color = Color::from_rgba(0, 0, 255, 255);
    pub const CYAN: Color = Color::from_rgba(0, 255, 255, 255);
    pub const MAGENTA: Color = Color::from_rgba(255, 0, 255, 255);
    pub const YELLOW: Color = Color::from_rgba(255, 255, 0, 255);
    pub const SIGNATURE_BLUE: Color = Color::from_rgba(58, 90, 115, 255);

    pub(crate) const fn compose(r: u16, g: u16, b: u16) -> Color {
        Color(r << 10 | g << 5 | b)
    }

    pub const fn from_rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
        if a == 0 {
            Color::TRANSPARENT
        } else {
            let r = reduce_bits(r);
            let g = reduce_bits(g);
            let b = reduce_bits(b);
            Color::compose(r, g, b)
        }
    }

    pub(crate) const fn decompose(self) -> (u16, u16, u16) {
        let r = (self.0 >> 10) & 31;
        let g = (self.0 >> 5) & 31;
        let b = self.0 & 31;

        (r, g, b)
    }

    pub const fn to_rgba(self) -> (f32, f32, f32, f32) {
        if self.is_transparent() {
            (0.0, 0.0, 0.0, 0.0)
        } else {
            let (r, g, b) = self.decompose();

            (r as f32 / 31.0, g as f32 / 31.0, b as f32 / 31.0, 1.0)
        }
    }

    #[inline]
    pub const fn is_transparent(self) -> bool {
        self.0 == Color::TRANSPARENT.0
    }

    pub const fn from_raw(value: u16) -> Self {
        if value & 0x8000 != 0 {
            Self::TRANSPARENT
        } else {
            Self(value)
        }
    }

    pub const fn to_raw(self) -> u16 {
        self.0
    }
}

impl Mul<(u16, u16, u16)> for Color {
    type Output = Self;

    fn mul(self, rhs: (u16, u16, u16)) -> Self::Output {
        let (lr, lg, lb) = self.decompose();
        let (rr, rg, rb) = rhs;

        let r = (lr * rr + 15) / 31;
        let g = (lg * rg + 15) / 31;
        let b = (lb * rb + 15) / 31;

        Color::compose(r, g, b)
    }
}

impl Mul<Self> for Color {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        if self.is_transparent() || rhs.is_transparent() {
            return Color::TRANSPARENT;
        }

        let channels = rhs.decompose();
        self * channels
    }
}

impl Mul<f32> for Color {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        if self.is_transparent() {
            Color::TRANSPARENT
        } else {
            let k = rhs.max(0.0);
            let (r, g, b) = self.decompose();
            let r = ((r as f32 * k).round() as u16).min(31);
            let g = ((g as f32 * k).round() as u16).min(31);
            let b = ((b as f32 * k).round() as u16).min(31);

            Color::compose(r, g, b)
        }
    }
}

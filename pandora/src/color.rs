#[derive(Debug, Clone, Copy, PartialEq, bitcode::Encode)]
pub struct Color16(pub u16);

pub struct Color32 {
    pub r: i32,
    pub g: i32,
    pub b: i32,
    pub a: i32,
}

fn reduce_bits(channel: i32) -> u16 {
    ((channel * 249 + 1014) >> 11).clamp(0, 31) as u16 // (c*31+127)/255
}

impl Color16 {
    pub const TRANSPARENT: Color16 = Color16(1 << 15);

    pub fn is_transparent(self) -> bool {
        self == Color16::TRANSPARENT
    }
}

impl Default for Color16 {
    fn default() -> Self {
        Color16::TRANSPARENT
    }
}

impl From<Color32> for Color16 {
    fn from(color: Color32) -> Self {
        if color.a > 0 {
            let r = reduce_bits(color.r);
            let g = reduce_bits(color.g >> 3);
            let b = reduce_bits(color.b >> 3);
            let result = r << 10 | g << 5 | b;
            Color16(result)
        } else {
            Color16::TRANSPARENT
        }
    }
}

impl From<&image::Rgb<u8>> for Color32 {
    fn from(value: &image::Rgb<u8>) -> Self {
        Color32 {
            r: value[0] as i32,
            g: value[1] as i32,
            b: value[2] as i32,
            a: 255,
        }
    }
}

impl From<&image::Rgba<u8>> for Color32 {
    fn from(value: &image::Rgba<u8>) -> Self {
        if value[3] < 128 {
            Color32 { r: 0, g: 0, b: 0, a: 0 }
        } else {
            Color32 {
                r: value[0] as i32,
                g: value[1] as i32,
                b: value[2] as i32,
                a: 255,
            }
        }
    }
}

use zerocopy::IntoBytes;

use super::{color::Color, geometry::IRect};

pub struct Image {
    data: Vec<Color>,
    width: u32,
    height: u32,
    has_transparency: bool,
}

impl Image {
    pub fn new(width: u32, height: u32) -> Image {
        Image {
            data: vec![Color::BLACK; (width * height) as usize],
            width,
            height,
            has_transparency: false,
        }
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[inline]
    pub fn has_transparency(&self) -> bool {
        self.has_transparency
    }

    pub fn put_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return;
        }
        self.data[(x + y * self.width as i32) as usize] = color;
    }

    pub fn get_pixel(&self, x: i32, y: i32) -> Color {
        let x = x.rem_euclid(self.width as i32);
        let y = y.rem_euclid(self.height as i32);

        self.data[(x + y * self.width as i32) as usize]
    }

    pub fn fill(&mut self, color: Color) {
        self.data.fill(color);
    }

    pub fn raw_data(&self) -> &[u8] {
        self.data.as_bytes()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.data.resize_with((width * height) as usize, Default::default);
        self.width = width;
        self.height = height;
    }

    pub fn get_bounds(&self) -> IRect {
        return IRect {
            x: 0,
            y: 0,
            width: self.width as i32,
            height: self.height as i32,
        };
    }
}

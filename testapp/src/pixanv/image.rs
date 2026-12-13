use zerocopy::IntoBytes;

use super::{color::Color, geometry::IRect};

pub struct Image {
    data: Vec<Color>,
    pub width: u32,
    pub height: u32,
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

    pub fn put_pixel(&mut self, x: i64, y: i64, color: Color) {
        if x < 0 || x >= self.width as i64 || y < 0 || y >= self.height as i64 {
            return;
        }
        self.data[(x + y * self.width as i64) as usize] = color;
    }

    pub fn get_pixel(&self, x: i64, y: i64) -> Color {
        let x = x.rem_euclid(self.width as i64);
        let y = y.rem_euclid(self.height as i64);

        self.data[(x + y * self.width as i64) as usize]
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

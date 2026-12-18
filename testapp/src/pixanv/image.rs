use std::{fs, io::Read, path::Path};

use anyhow::bail;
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

    pub fn load(filename: impl AsRef<Path>) -> anyhow::Result<Image> {
        let mut file = fs::File::open(filename)?;
        let mut buffer8 = [0u8; 1];
        let mut buffer16 = [0u8; 2];

        // format
        file.read_exact(&mut buffer8)?;
        if buffer8[0] != 0 {
            bail!("Incorrect image file format");
        }

        // size
        file.read_exact(&mut buffer16)?;
        let width = u16::from_le_bytes(buffer16) as u32;
        file.read_exact(&mut buffer16)?;
        let height = u16::from_le_bytes(buffer16) as u32;

        let mut has_transparency = false;

        let data_size = (width * height) as usize;
        println!("{}", data_size);
        let mut data = Vec::with_capacity(data_size);
        while data.len() < data_size {
            //println!("len {}/{}", data.len(), data_size);
            file.read_exact(&mut buffer8)?;
            let b1 = buffer8[0] as u16;
            if b1 >> 7 == 1 {
                let count = (b1 & 0b1111111) + 1;
                for _ in 0..count {
                    data.push(Color::TRANSPARENT);
                }
                has_transparency = true;
            } else {
                file.read_exact(&mut buffer8)?;
                let b2 = buffer8[0] as u16;
                data.push(Color(b1 << 8 | b2));
            }
        }

        println!("len:{} first:{}", data.len(), data[0].0);

        Ok(Image {
            data,
            width,
            height,
            has_transparency,
        })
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

    pub fn sample(&self, u: f32, v: f32) -> Color {
        let tx = (u * self.width as f32).floor() as i32;
        let ty = (v * self.height as f32).floor() as i32;

        let x = tx.rem_euclid(self.width as i32);
        let y = ty.rem_euclid(self.height as i32);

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

    pub fn bounds(&self) -> IRect {
        return IRect {
            x: 0,
            y: 0,
            width: self.width as i32,
            height: self.height as i32,
        };
    }
}

impl Default for Image {
    fn default() -> Self {
        Self {
            data: vec![],
            width: 0,
            height: 0,
            has_transparency: false,
        }
    }
}

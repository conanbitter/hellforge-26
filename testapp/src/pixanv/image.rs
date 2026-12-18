use std::{fs, io::Read, path::Path};

use anyhow::bail;
use zerocopy::IntoBytes;

use super::{color::Color, geometry::IRect};

#[derive(Default)]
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
        let mut data = Vec::with_capacity(data_size);
        while data.len() < data_size {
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

    #[inline]
    pub fn put_pixel_unchecked(&mut self, x: i32, y: i32, color: Color) {
        self.data[(x + y * self.width as i32) as usize] = color;
    }

    pub fn get_pixel(&self, x: i32, y: i32) -> Color {
        let x = x.rem_euclid(self.width as i32);
        let y = y.rem_euclid(self.height as i32);

        self.data[(x + y * self.width as i32) as usize]
    }

    #[inline]
    fn get_pixel_unchecked(&self, x: i32, y: i32) -> Color {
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

    fn blit_fast(&mut self, src: &Self, src_rect: IRect, dst_rect: IRect) {
        let width = src_rect.width as usize;
        for y in 0..src_rect.height {
            let dst_pos = (dst_rect.x + (dst_rect.y + y) * self.width as i32) as usize;
            let src_pos = (src_rect.x + (src_rect.y + y) * src.width as i32) as usize;

            self.data[dst_pos..dst_pos + width].copy_from_slice(&src.data[src_pos..src_pos + width]);
        }
    }

    fn blit_pixel(&mut self, src: &Self, src_rect: IRect, dst_rect: IRect) {
        for y in 0..src_rect.height {
            let src_y = src_rect.y + y;
            let dst_y = dst_rect.y + y;
            for x in 0..src_rect.width {
                let c = src.get_pixel_unchecked(src_rect.x + x, src_y);
                if !c.is_transparent() {
                    self.put_pixel_unchecked(dst_rect.x + x, dst_y, c);
                }
            }
        }
    }

    pub fn blit(&mut self, src: &Self, x: i32, y: i32, fragment: Option<IRect>) {
        let src_rect = if let Some(fragment) = fragment {
            IRect::intersect(fragment, src.bounds())
        } else {
            src.bounds()
        };

        let dst_rect = IRect::intersect(src_rect.move_to(x, y), self.bounds());
        if dst_rect.width <= 0 || dst_rect.height <= 0 {
            return;
        }
        let src_rect = dst_rect.move_to(src_rect.x + dst_rect.x - x, src_rect.y + dst_rect.y - y);

        if src.has_transparency {
            self.blit_pixel(src, src_rect, dst_rect);
        } else {
            self.blit_fast(src, src_rect, dst_rect);
        }
    }
}

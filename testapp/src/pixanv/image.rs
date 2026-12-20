use std::{fs, io::Read, path::Path};

use anyhow::bail;
use either::Either;
use zerocopy::IntoBytes;

use crate::pixanv::geometry::{FRect, transfer_changes_scaled};

use super::{
    color::Color,
    geometry::{IRect, transfer_changes},
};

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
        IRect {
            x: 0,
            y: 0,
            width: self.width as i32,
            height: self.height as i32,
        }
    }

    fn blit_fast(&mut self, src: &Self, src_rect: IRect, dst_rect: IRect, flip_y: bool) {
        let width = src_rect.width as usize;

        let src_iterator = if flip_y {
            Either::Right((src_rect.y..src_rect.y + src_rect.height).rev())
        } else {
            Either::Left(src_rect.y..src_rect.y + src_rect.height)
        };

        for (dst_y, src_y) in (dst_rect.y..dst_rect.y + src_rect.height).zip(src_iterator) {
            let dst_pos = (dst_rect.x + dst_y * self.width as i32) as usize;
            let src_pos = (src_rect.x + src_y * src.width as i32) as usize;

            self.data[dst_pos..dst_pos + width].copy_from_slice(&src.data[src_pos..src_pos + width]);
        }
    }

    fn blit_pixel(&mut self, src: &Self, src_rect: IRect, dst_rect: IRect, options: BlitOptions) {
        let src_y_iter = if options.flip_y {
            Either::Right((src_rect.y..src_rect.y + src_rect.height).rev())
        } else {
            Either::Left(src_rect.y..src_rect.y + src_rect.height)
        };
        let src_x_iter = if options.flip_x {
            Either::Right((src_rect.x..src_rect.x + src_rect.width).rev())
        } else {
            Either::Left(src_rect.x..src_rect.x + src_rect.width)
        };

        if options.tint == Color::WHITE {
            for (dst_y, src_y) in (dst_rect.y..dst_rect.y + src_rect.height).zip(src_y_iter) {
                for (dst_x, src_x) in (dst_rect.x..dst_rect.x + src_rect.width).zip(src_x_iter.clone()) {
                    let c = src.get_pixel_unchecked(src_x, src_y);
                    if !c.is_transparent() {
                        self.put_pixel_unchecked(dst_x, dst_y, c);
                    }
                }
            }
        } else {
            let (tr, tg, tb) = options.tint.decompose();
            for (dst_y, src_y) in (dst_rect.y..dst_rect.y + src_rect.height).zip(src_y_iter) {
                for (dst_x, src_x) in (dst_rect.x..dst_rect.x + src_rect.width).zip(src_x_iter.clone()) {
                    let c = src.get_pixel_unchecked(src_x, src_y);
                    if !c.is_transparent() {
                        let (r, g, b) = c.decompose();
                        let c = Color::compose(r * tr / 31, g * tg / 31, b * tb / 31);
                        self.put_pixel_unchecked(dst_x, dst_y, c);
                    }
                }
            }
        }
    }

    pub fn blit(&mut self, src: &Self, x: i32, y: i32, fragment: Option<IRect>, options: Option<BlitOptions>) {
        let mut src_rect = fragment.unwrap_or(src.bounds());
        let mut dst_rect = IRect {
            x,
            y,
            width: src_rect.width,
            height: src_rect.height,
        };

        let options = options.unwrap_or_default();

        let src_uncropped = src_rect;
        src_rect = IRect::intersect(src_rect, src.bounds());
        if src_rect.width <= 0 || src_rect.height <= 0 {
            return;
        }
        transfer_changes(&mut dst_rect, &src_uncropped, &src_rect, &options);

        let dst_uncropped = dst_rect;
        dst_rect = IRect::intersect(dst_rect, self.bounds());
        if dst_rect.width <= 0 || dst_rect.height <= 0 {
            return;
        }
        transfer_changes(&mut src_rect, &dst_uncropped, &dst_rect, &options);

        if src.has_transparency || options.tint != Color::WHITE || options.flip_x {
            self.blit_pixel(src, src_rect, dst_rect, options);
        } else {
            self.blit_fast(src, src_rect, dst_rect, options.flip_y);
        }
    }

    pub fn blit_scaled(&mut self, src: &Self, dst_rect: IRect, fragment: Option<IRect>, options: Option<BlitOptions>) {
        let mut src_rect: FRect = fragment.unwrap_or(src.bounds()).into();
        let src_orig = src_rect;
        let dst_orig: FRect = dst_rect.into();
        let mut dst_rect = dst_orig;

        let options = options.unwrap_or_default();

        let src_uncropped = src_rect;
        src_rect = FRect::intersect(src_rect, src.bounds().into());
        if src_rect.width <= 0.0 || src_rect.height <= 0.0 {
            return;
        }
        transfer_changes_scaled(&mut dst_rect, &src_uncropped, &src_rect, &options, &dst_orig, &src_orig);

        let dst_uncropped = dst_rect;
        dst_rect = FRect::intersect(dst_rect, self.bounds().into());
        if dst_rect.width <= 0.0 || dst_rect.height <= 0.0 {
            return;
        }
        transfer_changes_scaled(&mut src_rect, &dst_uncropped, &dst_rect, &options, &src_orig, &dst_orig);

        let y1 = dst_rect.y as i32;
        let y2 = (dst_rect.y + dst_rect.height) as i32;
        let x1 = dst_rect.x as i32;
        let x2 = (dst_rect.x + dst_rect.width) as i32;

        let xa = if options.flip_x {
            -src_rect.width / dst_rect.width
        } else {
            src_rect.width / dst_rect.width
        };
        let xb = if options.flip_x {
            src_rect.x + src_rect.width - dst_rect.x * xa
        } else {
            src_rect.x - dst_rect.x * xa
        };
        let ya = if options.flip_y {
            -src_rect.height / dst_rect.height
        } else {
            src_rect.height / dst_rect.height
        };
        let yb = if options.flip_y {
            src_rect.y + src_rect.height - dst_rect.y * ya
        } else {
            src_rect.y - dst_rect.y * ya
        };

        for dst_y in y1..y2 {
            for dst_x in x1..x2 {
                let src_x = ((dst_x as f32 + 0.5) * xa + xb) as i32;
                let src_y = ((dst_y as f32 + 0.5) * ya + yb) as i32;
                //println!("{}", dst_x as f32 * xa + xb);
                //println!("x:{}  y:{}", src_x, src_y);
                let c = src.get_pixel_unchecked(src_x, src_y);
                if !c.is_transparent() {
                    self.put_pixel_unchecked(dst_x, dst_y, c);
                }
            }
        }
    }
}

pub struct BlitOptions {
    pub tint: Color,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Default for BlitOptions {
    fn default() -> Self {
        Self {
            tint: Color::WHITE,
            flip_x: false,
            flip_y: false,
        }
    }
}

fn scaled_iter(src: i32, dst: i32) -> impl DoubleEndedIterator<Item = i32> + ExactSizeIterator + Clone {
    let s = src as u128;
    let d = dst as u128;

    (0..dst).map(move |i| ((i as u128 * s + s / 2) / d) as i32)
}

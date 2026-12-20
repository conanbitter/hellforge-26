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

        let ys = pixel_iter(src_rect.y, src_rect.height, flip_y);

        let mut dst_pos = dst_rect.y as usize * self.width as usize + dst_rect.x as usize;

        for sy in ys {
            let src_pos = sy as usize * src.width as usize + src_rect.x as usize;

            self.data[dst_pos..dst_pos + width].copy_from_slice(&src.data[src_pos..src_pos + width]);

            dst_pos += self.width as usize;
        }
    }

    fn blit_generic(
        &mut self,
        src: &Self,
        xs: impl Iterator<Item = (i32, i32)> + Clone,
        ys: impl Iterator<Item = (i32, i32)>,
        transform: impl Fn(Color) -> Color,
    ) {
        for (dy, sy) in ys {
            let src_row = sy as usize * src.width as usize;
            let dst_row = dy as usize * self.width as usize;

            for (dx, sx) in xs.clone() {
                let c = src.data[src_row + sx as usize];

                if !c.is_transparent() {
                    self.data[dst_row + dx as usize] = transform(c);
                }
            }
        }
    }

    fn blit_pixel_gen(
        &mut self,
        src: &Self,
        src_rect: IRect,
        dst_rect: IRect,
        options: &BlitOptions,
        transform: impl Fn(Color) -> Color,
    ) {
        let ys = pixel_iter(src_rect.y, src_rect.height, options.flip_y);

        let xs = pixel_iter(src_rect.x, src_rect.width, options.flip_x);

        for (y, sy) in ys.enumerate() {
            let src_row = sy as usize * src.width as usize;

            let dst_row = (dst_rect.y as usize + y) * self.width as usize + dst_rect.x as usize;

            for (x, sx) in xs.clone().enumerate() {
                let c = src.data[src_row + sx as usize];

                if !c.is_transparent() {
                    self.data[dst_row + x] = transform(c);
                }
            }
        }
    }

    fn blit_pixel(
        &mut self,
        src: &Self,
        xs: impl Iterator<Item = (i32, i32)> + Clone,
        ys: impl Iterator<Item = (i32, i32)>,
        tint: Color,
    ) {
        if tint == Color::WHITE {
            self.blit_generic(src, xs, ys, |c| c);
        } else {
            let (tr, tg, tb) = tint.decompose();

            self.blit_generic(src, xs, ys, |c| {
                let (r, g, b) = c.decompose();

                Color::compose(r * tr / 31, g * tg / 31, b * tb / 31)
            });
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
            let xs =
                (dst_rect.x..dst_rect.x + dst_rect.width).zip(pixel_iter(src_rect.x, src_rect.width, options.flip_x));

            let ys =
                (dst_rect.y..dst_rect.y + dst_rect.height).zip(pixel_iter(src_rect.y, src_rect.height, options.flip_y));

            self.blit_pixel(src, xs, ys, options.tint);
        } else {
            self.blit_fast(src, src_rect, dst_rect, options.flip_y);
        }
    }

    pub fn blit_scaled(&mut self, src: &Self, dst_rect: IRect, fragment: Option<IRect>, options: Option<BlitOptions>) {
        let src_rect = fragment.unwrap_or(src.bounds());

        if src_rect.width <= 0 || src_rect.height <= 0 || dst_rect.width <= 0 || dst_rect.height <= 0 {
            return;
        }

        if src_rect.width == dst_rect.width && src_rect.height == dst_rect.height {
            self.blit(src, dst_rect.x, dst_rect.y, Some(src_rect), options);
            return;
        }

        let options = options.unwrap_or_default();

        let xs = scaled_iter(
            src_rect.x,
            src_rect.width,
            dst_rect.x,
            dst_rect.width,
            self.width as i32,
            options.flip_x,
        )
        .filter(|&(_, sx)| (sx as u32) < src.width);

        let ys = scaled_iter(
            src_rect.y,
            src_rect.height,
            dst_rect.y,
            dst_rect.height,
            self.height as i32,
            options.flip_y,
        )
        .filter(|&(_, sy)| (sy as u32) < src.height);

        self.blit_pixel(src, xs, ys, options.tint);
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

fn pixel_iter(start: i32, size: i32, flip: bool) -> impl DoubleEndedIterator<Item = i32> + Clone {
    let step = if flip { -1 } else { 1 };
    let first = if flip { start + size - 1 } else { start };

    (0..size).map(move |i| first + i * step)
}

fn scaled_iter(
    src_start: i32,
    src_size: i32,
    dst_start: i32,
    dst_size: i32,
    dst_limit: i32,
    flip: bool,
) -> impl DoubleEndedIterator<Item = (i32, i32)> + Clone {
    let s = src_size as i64;
    let d = dst_size as i64;

    let begin = dst_start.max(0);
    let end = dst_start.saturating_add(dst_size).min(dst_limit);

    (begin..end).map(move |pos| {
        let i = pos as i64 - dst_start as i64;

        let i = if flip { d - 1 - i } else { i };

        let offset = (i * s + s / 2) / d;
        let src = src_start.saturating_add(offset as i32);

        (pos, src)
    })
}

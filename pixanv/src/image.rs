use std::{fs, io::Read, path::Path};

use anyhow::bail;
use zerocopy::IntoBytes;

use super::{color::Color, font::Font, geometry::IRect};

#[derive(Default)]
pub struct Image {
    data: Vec<Color>,
    width: u32,
    height: u32,
    may_have_transparency: bool,
}

impl Image {
    pub fn new(width: u32, height: u32) -> Image {
        Image {
            data: vec![Color::BLACK; (width * height) as usize],
            width,
            height,
            may_have_transparency: false,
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

        Self::read(file, width, height)
    }

    pub(crate) fn read(mut file: impl Read, width: u32, height: u32) -> anyhow::Result<Image> {
        let mut buffer8 = [0u8; 1];
        let mut may_have_transparency = false;

        let data_size = (width * height) as usize;
        let mut data = Vec::with_capacity(data_size);
        while data.len() < data_size {
            file.read_exact(&mut buffer8)?;
            let b1 = buffer8[0] as u16;
            if b1 >> 7 == 1 {
                let count = ((b1 & 0b1111111) + 1) as usize;
                if count > data_size - data.len() {
                    bail!("Invalid transparent pixel count");
                }
                for _ in 0..count {
                    data.push(Color::TRANSPARENT);
                }
                may_have_transparency = true;
            } else {
                file.read_exact(&mut buffer8)?;
                let b2 = buffer8[0] as u16;
                data.push(Color::from_raw(b1 << 8 | b2));
            }
        }

        Ok(Image {
            data,
            width,
            height,
            may_have_transparency,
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

    pub fn put_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return;
        }
        self.data[(x + y * self.width as i32) as usize] = color;
        self.may_have_transparency |= color.is_transparent();
    }

    pub fn get_pixel(&self, x: i32, y: i32) -> Color {
        if self.is_empty() {
            return Color::TRANSPARENT;
        }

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
        self.may_have_transparency = color.is_transparent();
    }

    pub(crate) fn raw_data(&self) -> &[u8] {
        self.data.as_bytes()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.data.resize((width * height) as usize, Color::BLACK);
        self.width = width;
        self.height = height;
        self.fill(Color::BLACK);
        self.may_have_transparency = false;
    }

    pub fn bounds(&self) -> IRect {
        IRect {
            x: 0,
            y: 0,
            width: self.width as i32,
            height: self.height as i32,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    fn blit_fast(&mut self, src: &Self, xs: BlitAxis, ys: impl Iterator<Item = (i32, i32)>) {
        let width = xs.len();
        let src_x = xs.src_start();
        let dst_x = xs.dst_start();

        let src_stride = src.width as usize;
        let dst_stride = self.width as usize;

        for (dy, sy) in ys {
            let src_pos = sy as usize * src_stride + src_x;
            let dst_pos = dy as usize * dst_stride + dst_x;

            self.data[dst_pos..dst_pos + width].copy_from_slice(&src.data[src_pos..src_pos + width]);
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

    pub fn blit_simple(&mut self, src: &Self, x: i32, y: i32) {
        let Some(xs) = BlitAxis::new(0, x, src.width as i32, src.width as i32, self.width as i32, false) else {
            return;
        };

        let Some(ys) = BlitAxis::new(0, y, src.height as i32, src.height as i32, self.height as i32, false) else {
            return;
        };

        if src.may_have_transparency {
            self.blit_pixel(src, xs.iter(), ys.iter(), Color::WHITE);
        } else {
            self.blit_fast(src, xs, ys.iter());
        }
    }

    pub fn blit(&mut self, src: &Self, x: i32, y: i32, fragment: Option<IRect>, options: Option<BlitOptions>) {
        let rect = fragment.unwrap_or_else(|| src.bounds());
        let options = options.unwrap_or_default();

        let Some(xs) = BlitAxis::new(
            rect.x,
            x,
            rect.width,
            src.width as i32,
            self.width as i32,
            options.flip_x,
        ) else {
            return;
        };

        let Some(ys) = BlitAxis::new(
            rect.y,
            y,
            rect.height,
            src.height as i32,
            self.height as i32,
            options.flip_y,
        ) else {
            return;
        };

        if src.may_have_transparency || options.tint != Color::WHITE || options.flip_x {
            self.blit_pixel(src, xs.iter(), ys.iter(), options.tint);
        } else {
            self.blit_fast(src, xs, ys.iter());
        }
    }

    pub fn blit_scaled(&mut self, src: &Self, dst_rect: IRect, fragment: Option<IRect>, options: Option<BlitOptions>) {
        let rect = fragment.unwrap_or_else(|| src.bounds());

        if rect.width == dst_rect.width && rect.height == dst_rect.height {
            self.blit(src, dst_rect.x, dst_rect.y, Some(rect), options);
            return;
        }

        let options = options.unwrap_or_default();

        let Some(xs) = BlitAxis::new_scaled(
            rect.x,
            dst_rect.x,
            rect.width,
            dst_rect.width,
            src.width as i32,
            self.width as i32,
            options.flip_x,
        ) else {
            return;
        };

        let Some(ys) = BlitAxis::new_scaled(
            rect.y,
            dst_rect.y,
            rect.height,
            dst_rect.height,
            src.height as i32,
            self.height as i32,
            options.flip_y,
        ) else {
            return;
        };

        if rect.width == dst_rect.width && !options.flip_x && !src.may_have_transparency && options.tint == Color::WHITE
        {
            self.blit_fast(src, xs, ys.iter_scaled());
        } else {
            self.blit_pixel(src, xs.iter_scaled(), ys.iter_scaled(), options.tint);
        }
    }

    pub fn print_color(&mut self, font: &Font, x: i32, y: i32, text: &str, color: Color) -> (i32, i32) {
        if font.glyphs.is_empty() {
            return (x, y);
        }

        let mut xc = x;
        let mut yc = y;
        let blit_options = BlitOptions {
            tint: color,
            ..Default::default()
        };
        for c in text.chars() {
            match c {
                ' ' => xc += font.space_width + font.letter_space,
                '\n' => {
                    yc += font.line_height;
                    xc = x;
                }
                _ => {
                    let glyph = font.glyphs.get(&c).unwrap_or_else(|| &font.glyphs[&font.fallback]);
                    self.blit(
                        &glyph.image,
                        xc + glyph.x_offset,
                        yc + glyph.y_offset,
                        None,
                        Some(blit_options),
                    );
                    xc += glyph.advance + font.letter_space;
                }
            }
        }
        (xc, yc)
    }

    pub fn print(&mut self, font: &Font, x: i32, y: i32, text: &str) -> (i32, i32) {
        self.print_color(font, x, y, text, Color::WHITE)
    }
}

#[derive(Clone, Copy)]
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

#[derive(Clone, Copy, Debug)]
struct BlitAxis {
    src: i32,
    dst: i32,
    src_size: i32,
    dst_size: i32,
    begin: i32,
    end: i32,
    flip: bool,
}

impl BlitAxis {
    fn new_scaled(
        src: i32,
        dst: i32,
        src_size: i32,
        dst_size: i32,
        src_limit: i32,
        dst_limit: i32,
        flip: bool,
    ) -> Option<Self> {
        if src_size <= 0 || dst_size <= 0 {
            return None;
        }

        let s = src_size as i64;
        let d = dst_size as i64;

        let mut begin = 0.max(-(dst as i64));
        let mut end = d.min(dst_limit as i64 - dst as i64);

        if begin >= end {
            return None;
        }

        let inverse = |x: i64| {
            let x = x.clamp(0, s);

            if s == d { x } else { (x * d + s - 1 - s / 2) / s }
        };

        let left = inverse(-(src as i64));
        let right = inverse(src_limit as i64 - src as i64);

        if flip {
            begin = begin.max(d - right);
            end = end.min(d - left);
        } else {
            begin = begin.max(left);
            end = end.min(right);
        }

        if begin >= end {
            return None;
        }

        Some(Self {
            src,
            dst,
            src_size,
            dst_size,
            begin: begin as i32,
            end: end as i32,
            flip,
        })
    }

    fn new(src: i32, dst: i32, size: i32, src_limit: i32, dst_limit: i32, flip: bool) -> Option<Self> {
        Self::new_scaled(src, dst, size, size, src_limit, dst_limit, flip)
    }

    #[inline]
    fn len(&self) -> usize {
        (self.end - self.begin) as usize
    }

    #[inline]
    fn dst_start(&self) -> usize {
        (self.dst + self.begin) as usize
    }

    #[inline]
    fn src_start(&self) -> usize {
        debug_assert_eq!(self.src_size, self.dst_size);
        debug_assert!(!self.flip);

        (self.src + self.begin) as usize
    }

    fn iter(self) -> impl DoubleEndedIterator<Item = (i32, i32)> + ExactSizeIterator + Clone {
        debug_assert_eq!(self.src_size, self.dst_size);

        let step = if self.flip { -1 } else { 1 };
        let first = if self.flip { self.src_size - 1 } else { 0 };

        (self.begin..self.end).map(move |i| (self.dst + i, self.src + (first + i * step)))
    }

    fn iter_scaled(self) -> impl DoubleEndedIterator<Item = (i32, i32)> + ExactSizeIterator + Clone {
        let s = self.src_size as i64;
        let d = self.dst_size as i64;

        let step = if self.flip { -1 } else { 1 };

        let first = if self.flip { d - 1 } else { 0 };

        (self.begin..self.end).map(move |i| {
            let j = first + i as i64 * step;
            let offset = (j * s + s / 2) / d;

            (self.dst + i, self.src + offset as i32)
        })
    }
}

use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};

use image::{ImageReader, RgbaImage};
use pixanv::{FormatId, IRect};

use crate::color::{Color16, Color32};

pub struct PandoraImage {
    pub data: Vec<Color16>,
    pub width: u32,
    pub height: u32,
}

pub const MAX_TRANSP_COUNT8: u8 = 1 << 7;

impl PandoraImage {
    pub fn load(filename: impl AsRef<Path>) -> anyhow::Result<PandoraImage> {
        let img = ImageReader::open(filename)?.decode()?.to_rgba8();
        let width = img.width();
        let height = img.height();

        let mut data: Vec<Color16> = vec![Color16::TRANSPARENT; (width * height) as usize];

        for (ic, oc) in img.pixels().zip(data.iter_mut()) {
            *oc = Color32::from(ic).into();
            if *oc == Color16::TRANSPARENT {}
        }

        Ok(PandoraImage { data, width, height })
    }

    pub fn save(&self, filename: impl AsRef<Path>) -> anyhow::Result<()> {
        let file = fs::File::create(filename)?;
        let mut file = BufWriter::new(file);

        // Header
        file.write_all(&[FormatId::ImageV1 as u8])?;
        file.write_all(&(self.width as u16).to_le_bytes())?;
        file.write_all(&(self.height as u16).to_le_bytes())?;

        // RLE_ZERO compression
        let mut accum = 0u8;
        for pixel in &self.data {
            if pixel.is_transparent() {
                if accum < MAX_TRANSP_COUNT8 {
                    accum += 1;
                } else {
                    file.write_all(&[(accum - 1) | 1 << 7])?;
                    accum = 1;
                }
            } else {
                if accum > 0 {
                    file.write_all(&[(accum - 1) | 1 << 7])?;
                    accum = 0;
                }
                file.write_all(&pixel.0.to_be_bytes())?;
            }
        }
        if accum > 0 {
            file.write_all(&[(accum - 1) | 1 << 7])?;
        }

        file.flush()?;

        Ok(())
    }

    pub fn debug_save(filename: impl AsRef<Path>, image: &PandoraImage) -> anyhow::Result<()> {
        let mut img = RgbaImage::new(image.width, image.height);
        for (x, y, color) in img.enumerate_pixels_mut() {
            let src_color = Color32::from(image.data[(x + y * image.width) as usize]);
            color[0] = src_color.r as u8;
            color[1] = src_color.g as u8;
            color[2] = src_color.b as u8;
            color[3] = src_color.a as u8;
        }
        img.save(filename)?;
        Ok(())
    }

    pub fn write_fragment(&self, mut w: impl Write, fragment: IRect) -> anyhow::Result<()> {
        if fragment.width <= 0 && fragment.height <= 0 {
            return Ok(());
        }

        let mut accum = 0u8;
        for py in fragment.y..fragment.y + fragment.height {
            for px in fragment.x..fragment.x + fragment.width {
                let pixel = self.data[(px + py * self.width as i32) as usize];
                if pixel.is_transparent() {
                    if accum < MAX_TRANSP_COUNT8 {
                        accum += 1;
                    } else {
                        w.write_all(&[(accum - 1) | 1 << 7])?;
                        accum = 1;
                    }
                } else {
                    if accum > 0 {
                        w.write_all(&[(accum - 1) | 1 << 7])?;
                        accum = 0;
                    }
                    w.write_all(&pixel.0.to_be_bytes())?;
                }
            }
        }
        if accum > 0 {
            w.write_all(&[(accum - 1) | 1 << 7])?;
        }
        Ok(())
    }
}

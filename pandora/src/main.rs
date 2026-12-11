use image::ImageReader;
use lz4_flex::compress_prepend_size;

use crate::color::{Color16, Color32};
use std::{fs, io::Write, path::Path};

mod color;

#[derive(bitcode::Encode)]
struct PandoraImage {
    data: Vec<Color16>,
    pub width: u32,
    pub height: u32,
    has_transparency: bool,
}

fn load(filename: impl AsRef<Path>) -> anyhow::Result<PandoraImage> {
    let img = ImageReader::open(filename)?.decode()?.to_rgba8();
    let width = img.width();
    let height = img.height();

    let mut data: Vec<Color16> = vec![Color16::TRANSPARENT; (width * height) as usize];
    let mut has_transparency = false;

    for (ic, oc) in img.pixels().zip(data.iter_mut()) {
        *oc = Color32::from(ic).into();
        if *oc == Color16::TRANSPARENT {
            has_transparency = true;
        }
    }

    Ok(PandoraImage {
        data,
        width,
        height,
        has_transparency,
    })
}

const MAX_TRANSP_COUNT: u16 = 1 << 15;

fn save(filename: impl AsRef<Path>, image: &PandoraImage) -> anyhow::Result<()> {
    let mut file = fs::File::create(filename)?;

    // RLE_ZERO compression
    let mut data: Vec<u16> = vec![];
    let mut accum = 0u16;
    for pixel in &image.data {
        if pixel.is_transparent() {
            if accum < MAX_TRANSP_COUNT {
                accum += 1;
            } else {
                data.push(accum - 1);
                accum = 1;
            }
        } else {
            if accum > 0 {
                data.push(accum - 1);
                accum = 0;
            }
            data.push(pixel.0);
        }
    }
    if accum > 0 {
        data.push(accum - 1);
    }

    // Header
    file.write_all(&image.width.to_le_bytes())?;
    file.write_all(&image.height.to_le_bytes())?;
    if image.has_transparency {
        file.write_all(&1u8.to_le_bytes())?;
    } else {
        file.write_all(&0u8.to_le_bytes())?;
    }

    // Data
    for entry in data {
        file.write_all(&entry.to_le_bytes())?;
    }

    file.flush()?;

    Ok(())
}

fn encode(filename: impl AsRef<Path>, image: &PandoraImage) -> anyhow::Result<()> {
    let data = bitcode::encode(image);
    let compressed: Vec<u8> = compress_prepend_size(&data);
    fs::write(filename, &compressed)?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let im = load("assets/transparent.png")?;
    //save("assets/transparent.pim", &im)?;
    encode("assets/transparent.zbit", &im)?;
    Ok(())
}

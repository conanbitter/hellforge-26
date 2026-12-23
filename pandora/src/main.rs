use flate2::{Compression, write::ZlibEncoder};
use image::{ImageReader, RgbaImage};
use lz4_flex::compress_prepend_size;

use crate::color::{Color16, Color32};
use std::{
    cmp::{max, min},
    collections::HashMap,
    fs,
    io::Write,
    path::Path,
};

mod color;

#[repr(u8)]
enum FormatId {
    ImageV1,
    FontV1,
}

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

const MAX_TRANSP_COUNT16: u16 = 1 << 15;

fn save(filename: impl AsRef<Path>, image: &PandoraImage) -> anyhow::Result<()> {
    let mut file = fs::File::create(filename)?;

    // RLE_ZERO compression
    let mut data: Vec<u16> = vec![];
    let mut accum = 0u16;
    for pixel in &image.data {
        if pixel.is_transparent() {
            if accum < MAX_TRANSP_COUNT16 {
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
    file.write_all(&(image.width as u16).to_le_bytes())?;
    file.write_all(&(image.height as u16).to_le_bytes())?;

    // Data
    for entry in data {
        file.write_all(&entry.to_le_bytes())?;
    }

    file.flush()?;

    Ok(())
}

const MAX_TRANSP_COUNT8: u8 = 1 << 7;

fn save2(filename: impl AsRef<Path>, image: &PandoraImage, rle: bool, deflate: bool) -> anyhow::Result<()> {
    let mut file = fs::File::create(filename)?;

    let mut image_data = if rle {
        // RLE_ZERO compression
        let mut data: Vec<u8> = vec![];
        let mut accum = 0u8;
        for pixel in &image.data {
            if pixel.is_transparent() {
                if accum < MAX_TRANSP_COUNT8 {
                    accum += 1;
                } else {
                    data.push((accum - 1) | 1 << 7);
                    accum = 1;
                }
            } else {
                if accum > 0 {
                    data.push((accum - 1) | 1 << 7);
                    accum = 0;
                }
                let bytes = pixel.0.to_le_bytes();
                data.push(bytes[1]);
                data.push(bytes[0]);
            }
        }
        if accum > 0 {
            data.push((accum - 1) | 1 << 7);
        }
        data
    } else {
        image.data.iter().flat_map(|c| u16::to_le_bytes(c.0)).collect()
    };

    // Header
    file.write_all(&[FormatId::ImageV1 as u8])?;
    file.write_all(&(image.width as u16).to_le_bytes())?;
    file.write_all(&(image.height as u16).to_le_bytes())?;

    if deflate {
        //image_data = compress_prepend_size(&image_data);
        let mut e = ZlibEncoder::new(Vec::new(), Compression::best());
        e.write_all(&image_data)?;
        image_data = e.flush_finish()?;
    }
    //let compressed: Vec<u8> = compress_prepend_size(&data);

    // Data
    //for entry in compressed {
    //    file.write_all(&[entry])?;
    //}
    file.write_all(&image_data)?;
    //println!("size {} first:{}", data.len(), image.data[0].0);
    //file.write_all(&compressed)?;

    file.flush()?;

    Ok(())
}

fn encode(filename: impl AsRef<Path>, image: &PandoraImage) -> anyhow::Result<()> {
    let data = bitcode::encode(image);
    let compressed: Vec<u8> = compress_prepend_size(&data);
    fs::write(filename, &compressed)?;
    Ok(())
}

fn debug_save(filename: impl AsRef<Path>, image: &PandoraImage) -> anyhow::Result<()> {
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

const CHARS: &str =
    " !\"#$%&\'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\x7f";
const FALLBACK: char = '\x7f';
const ROWS: u32 = 6;
const COLS: u32 = 16;
const SPACE_WIDTH: i32 = 6;
const LETTER_SPACE: i32 = 1;
const SPACE_CODE: u32 = 32;

struct CharEntry {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    y_offset: i32,
}

#[derive(Debug)]
enum CharSequenceEntry {
    Single(u32),
    Range(u32, u32),
}

const RANGE_TAG: u32 = 1 << 31;

fn encode_fragment(image: &PandoraImage, x: i32, y: i32, width: i32, height: i32) -> Option<Vec<u8>> {
    if width <= 0 && height <= 0 {
        return None;
    }

    // RLE_ZERO compression
    let mut data: Vec<u8> = vec![];
    let mut accum = 0u8;

    for py in y..y + height {
        for px in x..x + width {
            let pixel = image.data[(px + py * image.width as i32) as usize];
            if pixel.is_transparent() {
                if accum < MAX_TRANSP_COUNT8 {
                    accum += 1;
                } else {
                    data.push((accum - 1) | 1 << 7);
                    accum = 1;
                }
            } else {
                if accum > 0 {
                    data.push((accum - 1) | 1 << 7);
                    accum = 0;
                }
                let bytes = pixel.0.to_le_bytes();
                data.push(bytes[1]);
                data.push(bytes[0]);
            }
        }
    }

    if accum > 0 {
        data.push((accum - 1) | 1 << 7);
    }

    Some(data)
}

fn main() -> anyhow::Result<()> {
    let mut im = load("assets/transparent.png")?;
    //im.data[0] = Color16(0x7FFF);
    save2("assets/compr_test_norle_zlib.pim", &im, false, true)?;
    //debug_save("assets/test1_debug.png", &im)?;
    //encode("assets/transparent.zbit", &im)?;
    /*
    let font_image = load("assets/font.png")?;
    let cell_width = font_image.width / COLS;
    let cell_height = font_image.height / ROWS;
    let mut border_top = cell_height as i32;
    let mut border_bottom = cell_height as i32;

    let mut codes: Vec<u32> = CHARS.chars().map(|c| c as u32).collect();
    let mut char_map = HashMap::new();

    for ((c, r), code) in (0..ROWS).flat_map(move |r| (0..COLS).map(move |c| (c, r))).zip(&codes) {
        let top = (r * cell_height) as i32;
        let bottom = ((r + 1) * cell_height) as i32;
        let left = (c * cell_width) as i32;
        let right = ((c + 1) * cell_width) as i32;

        let mut x1 = right;
        let mut x2 = left;
        let mut y1 = bottom;
        let mut y2 = top;
        for y in top..bottom {
            for x in left..right {
                let col = font_image.data[(x + y * font_image.width as i32) as usize];
                if !col.is_transparent() {
                    x1 = min(x1, x);
                    x2 = max(x2, x);
                    y1 = min(y1, y);
                    y2 = max(y2, y);
                }
            }
        }

        border_top = min(border_top, y1 - top);
        border_bottom = min(border_bottom, bottom - 1 - y2);

        char_map.insert(
            *code,
            CharEntry {
                x: x1,
                y: y1,
                width: max(x2 - x1 + 1, 0),
                height: max(y2 - y1 + 1, 0),
                y_offset: y1 - top,
            },
        );
    }
    let line_height = cell_height as i32 - border_top - border_bottom;
    println!("line height {}", line_height);

    //codes.swap_remove()
    codes.sort_unstable();
    codes.dedup();
    if let Ok(pos) = codes.binary_search(&SPACE_CODE) {
        codes.remove(pos);
    }
    let mut char_sequence = Vec::new();
    let mut range_start = u32::MAX;
    let mut range_end = u32::MAX;
    for code in &codes {
        if code.saturating_sub(range_start) == 1 || code.saturating_sub(range_end) == 1 {
            range_end = *code;
        } else {
            if range_start != u32::MAX {
                if range_end - range_start == 0 {
                    char_sequence.push(CharSequenceEntry::Single(range_start));
                } else {
                    char_sequence.push(CharSequenceEntry::Range(range_start, range_end));
                }
            }
            range_start = *code;
            range_end = *code;
        }
    }
    if range_start != u32::MAX {
        if range_end - range_start == 0 {
            char_sequence.push(CharSequenceEntry::Single(range_start));
        } else {
            char_sequence.push(CharSequenceEntry::Range(range_start, range_end));
        }
    }

    println!("{:?}", char_sequence);

    let mut file = fs::File::create("assets/font.pfn")?;

    file.write_all(&[FormatId::FontV1 as u8])?;
    file.write_all(&(FALLBACK as u32).to_le_bytes())?;
    file.write_all(&[line_height as u8])?;
    file.write_all(&(LETTER_SPACE as i8).to_le_bytes())?;
    file.write_all(&[SPACE_WIDTH as u8])?;

    file.write_all(&(char_sequence.len() as u32).to_le_bytes())?;
    for entry in char_sequence {
        match entry {
            CharSequenceEntry::Single(code) => {
                file.write_all(&code.to_le_bytes())?;
            }
            CharSequenceEntry::Range(start_code, end_code) => {
                file.write_all(&(start_code | RANGE_TAG).to_le_bytes())?;
                file.write_all(&end_code.to_le_bytes())?;
            }
        }
    }

    for code in &codes {
        let entry = &char_map[code];
        file.write_all(&[0u8])?; //x offset
        file.write_all(&(entry.y_offset as i8).to_le_bytes())?; // yoffset
        file.write_all(&(entry.width as i8).to_le_bytes())?; // advance
        file.write_all(&[entry.width as u8])?; // width
        file.write_all(&[entry.height as u8])?; // height

        if let Some(image_data) = encode_fragment(&font_image, entry.x, entry.y, entry.width, entry.height) {
            file.write_all(&image_data)?;
        }
    }

    file.flush()?;
    */

    Ok(())
}

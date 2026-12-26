use std::{collections::HashMap, fs, io::Read, path::Path};

use anyhow::{Context, bail};

use crate::Image;

pub(crate) struct FontGlyph {
    pub(crate) image: super::Image,
    pub(crate) x_offset: i32,
    pub(crate) y_offset: i32,
    pub(crate) advance: i32,
}

#[derive(Default)]
pub struct Font {
    pub(crate) fallback: char,
    pub(crate) line_height: i32,
    pub(crate) letter_space: i32,
    pub(crate) space_width: i32,
    pub(crate) glyphs: HashMap<char, FontGlyph>,
}

const RANGE_TAG: u32 = 1 << 31;

impl Font {
    pub fn load(filename: impl AsRef<Path>) -> anyhow::Result<Font> {
        let file = fs::File::open(filename)?;

        if read_u8(&file)? != 1 {
            bail!("Incorrect font file format");
        }
        let fallback = char::from_u32(read_u32(&file)?).context("Invalid fallback char")?;
        let line_height = read_u8(&file)? as i32;
        let letter_space = read_i8(&file)? as i32;
        let space_width = read_u8(&file)? as i32;
        let char_list_len = read_u32(&file)?;

        let mut char_list = vec![];
        for _ in 0..char_list_len {
            let code = read_u32(&file)?;
            if (code & RANGE_TAG) != 0 {
                let range_start = char::from_u32(code & !RANGE_TAG).context("Invalid range start char")?;
                let range_end = char::from_u32(read_u32(&file)?).context("Invalid range end char")?;
                char_list.extend(range_start..=range_end);
            } else {
                char_list.push(char::from_u32(code).context("Invalid char code")?);
            }
        }

        let mut glyphs = HashMap::new();

        for glyph in char_list {
            let x_offset = read_i8(&file)? as i32;
            let y_offset = read_i8(&file)? as i32;
            let advance = read_i8(&file)? as i32;
            let width = read_u8(&file)? as u32;
            let height = read_u8(&file)? as u32;

            let image = Image::read(&file, width, height)?;

            glyphs.insert(
                glyph,
                FontGlyph {
                    image,
                    x_offset,
                    y_offset,
                    advance,
                },
            );
        }

        Ok(Font {
            fallback,
            line_height,
            letter_space,
            space_width,
            glyphs,
        })
    }
}

fn read_u32(mut file: impl Read) -> anyhow::Result<u32> {
    let mut buf = [0u8; 4];
    file.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

fn read_u16(mut file: impl Read) -> anyhow::Result<u16> {
    let mut buf = [0u8; 2];
    file.read_exact(&mut buf)?;
    Ok(u16::from_le_bytes(buf))
}

fn read_i8(mut file: impl Read) -> anyhow::Result<i8> {
    let mut buf = [0u8; 1];
    file.read_exact(&mut buf)?;
    Ok(buf[0] as i8)
}

fn read_u8(mut file: impl Read) -> anyhow::Result<u8> {
    let mut buf = [0u8; 1];
    file.read_exact(&mut buf)?;
    Ok(buf[0])
}

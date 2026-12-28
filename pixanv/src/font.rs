use std::collections::HashMap;

use anyhow::{Context, bail};

use super::{
    content::{AssetFile, LoadableResource},
    image::Image,
};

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

impl LoadableResource for Font {
    fn load(file: &mut AssetFile) -> anyhow::Result<Self> {
        if file.read_u8()? != 1 {
            bail!("Incorrect font file format");
        }
        let fallback = char::from_u32(file.read_u32()?).context("Invalid fallback char")?;
        let line_height = file.read_u8()? as i32;
        let letter_space = file.read_i8()? as i32;
        let space_width = file.read_u8()? as i32;
        let char_list_len = file.read_u32()?;

        let mut char_list = vec![];
        for _ in 0..char_list_len {
            let code = file.read_u32()?;
            if (code & RANGE_TAG) != 0 {
                let range_start = char::from_u32(code & !RANGE_TAG).context("Invalid range start char")?;
                let range_end = char::from_u32(file.read_u32()?).context("Invalid range end char")?;
                char_list.extend(range_start..=range_end);
            } else {
                char_list.push(char::from_u32(code).context("Invalid char code")?);
            }
        }

        let mut glyphs = HashMap::new();

        for glyph in char_list {
            let x_offset = file.read_i8()? as i32;
            let y_offset = file.read_i8()? as i32;
            let advance = file.read_i8()? as i32;
            let width = file.read_u8()? as u32;
            let height = file.read_u8()? as u32;

            let image = Image::read(file, width, height)?;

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

        anyhow::ensure!(
            glyphs.contains_key(&fallback),
            "Font does not contain its fallback glyph"
        );

        Ok(Font {
            fallback,
            line_height,
            letter_space,
            space_width,
            glyphs,
        })
    }
}

use std::{
    cmp::{max, min},
    collections::HashMap,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::Context;
use pixanv::{FormatId, IRect};
use serde::{Deserialize, Serialize};

use crate::pan_image::PandoraImage;

#[derive(Debug, Deserialize, Serialize)]
pub struct FontConfig {
    pub image: PathBuf,
    pub chars: String,
    pub fallback: char,
    pub rows: u32,
    pub cols: u32,
    pub space_width: i32,
    pub letter_space: i32,
}

struct CharEntry {
    fragment: IRect,
    y_offset: i32,
}

enum CharSequenceEntry {
    Single(u32),
    Range(u32, u32),
}

const RANGE_TAG: u32 = 1 << 31;
const SPACE_CODE: u32 = 32;

pub fn convert_font(config: impl AsRef<Path>, output: impl AsRef<Path>) -> anyhow::Result<()> {
    let config_path = config.as_ref().parent().context("Path is directory")?.to_owned();
    let config_file = File::open(config)?;
    let config: FontConfig = yaml_serde::from_reader(config_file)?;

    let image_filename = config_path.join(config.image);
    let font_image = PandoraImage::load(image_filename)?;
    let cell_width = font_image.width / config.cols;
    let cell_height = font_image.height / config.rows;
    let mut border_top = cell_height as i32;
    let mut border_bottom = cell_height as i32;

    let mut codes: Vec<u32> = config.chars.chars().map(|c| c as u32).collect();
    let mut char_map = HashMap::new();

    for ((c, r), code) in (0..config.rows)
        .flat_map(move |r| (0..config.cols).map(move |c| (c, r)))
        .zip(&codes)
    {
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
                fragment: IRect {
                    x: x1,
                    y: y1,
                    width: max(x2 - x1 + 1, 0),
                    height: max(y2 - y1 + 1, 0),
                },
                y_offset: y1 - top,
            },
        );
    }
    let line_height = cell_height as i32 - border_top - border_bottom;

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

    let mut file = File::create(output)?;

    file.write_all(&[FormatId::FontV1 as u8])?;
    file.write_all(&(config.fallback as u32).to_le_bytes())?;
    file.write_all(&[line_height as u8])?;
    file.write_all(&(config.letter_space as i8).to_le_bytes())?;
    file.write_all(&[config.space_width as u8])?;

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
        file.write_all(&(entry.fragment.width as i8).to_le_bytes())?; // advance
        file.write_all(&[entry.fragment.width as u8])?; // width
        file.write_all(&[entry.fragment.height as u8])?; // height

        font_image.write_fragment(&file, entry.fragment)?;
    }

    file.flush()?;
    Ok(())
}

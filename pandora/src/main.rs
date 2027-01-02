use serde::{Deserialize, Serialize};

use crate::pan_font::{FontConfig, convert_font};
use std::{fs::File, path::PathBuf};

mod color;
mod pan_font;
mod pan_image;

#[derive(Debug, Deserialize, Serialize)]
enum FileParams {
    Font(FontConfig),
    Image,
}

#[derive(Debug, Deserialize, Serialize)]
struct FileItem {
    pub from: PathBuf,
    pub name: String,
    pub params: FileParams,
}

fn main() -> anyhow::Result<()> {
    let font_config = FontConfig {
        image: PathBuf::from("assets/font.png"),
        chars: String::from(
            " !\"#$%&\'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\x7f",
        ),
        fallback: '\x7f',
        rows: 6,
        cols: 16,
        space_width: 6,
        letter_space: 1,
    };

    let f = File::open("assets/main.font.yml")?;
    let conf: FontConfig = yaml_serde::from_reader(f)?;
    println!("{:?}\n\n", conf);

    println!("{}\n", yaml_serde::to_string(&font_config)?);

    let arc = vec![
        FileItem {
            from: PathBuf::from("assets/tex/wall1.png"),
            name: String::from("walls/wall1"),
            params: FileParams::Image,
        },
        FileItem {
            from: PathBuf::from("assets/tex/wall2.png"),
            name: String::from("walls/wall2"),
            params: FileParams::Image,
        },
        FileItem {
            from: PathBuf::from("assets/font.png"),
            name: String::from("main_font"),
            params: FileParams::Font(font_config),
        },
        FileItem {
            from: PathBuf::from("assets/cursor.png"),
            name: String::from("cursor"),
            params: FileParams::Image,
        },
    ];
    println!("{}", yaml_serde::to_string(&arc)?);
    convert_font("assets/main.font.yml", "assets/test.fon")?;

    Ok(())
}

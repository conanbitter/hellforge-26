use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct FontConfig {
    pub chars: String,
    pub fallback: char,
    pub rows: u32,
    pub cols: u32,
    pub space_width: i32,
    pub letter_space: i32,
}

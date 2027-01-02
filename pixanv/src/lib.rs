mod appwindow;
mod color;
mod content;
mod font;
mod geometry;
mod gfx;
mod image;
mod input;

pub use appwindow::{AppConfig, AppContext, AppWindow, Application};
pub use color::Color;
pub use content::{AssetFile, Content, FormatId, LoadableResource};
pub use font::{Font, TextCursor};
pub use geometry::{FRect, IRect};
pub use image::{BlitOptions, Image};
pub use input::{CursorMode, InputButton};

pub type Result<T> = anyhow::Result<T>;
pub type Error = anyhow::Error;
pub use anyhow::bail;
pub use anyhow::ensure;

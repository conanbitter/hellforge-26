use std::{
    fs::File,
    io::{BufReader, Read},
    path::PathBuf,
};

use anyhow::Context;

#[repr(u8)]
pub enum FormatId {
    ImageV1,
    FontV1,
}
pub struct Content {
    root: PathBuf,
}

pub struct AssetFile(BufReader<File>);

pub trait LoadableResource {
    fn load(file: &mut AssetFile) -> anyhow::Result<Self>
    where
        Self: std::marker::Sized;
}

impl Content {
    pub fn new(root: &str) -> Content {
        Content {
            root: PathBuf::from(root),
        }
    }

    pub fn request(&self, name: &str) -> anyhow::Result<AssetFile> {
        let file = File::open(self.root.join(name))?;
        let reader = BufReader::new(file);
        Ok(AssetFile(reader))
    }

    pub fn load<L: LoadableResource>(&self, name: &str) -> anyhow::Result<L> {
        let mut file = self
            .request(name)
            .with_context(|| format!("Failed to find asset '{name}'"))?;

        L::load(&mut file).with_context(|| format!("Failed to load asset '{name}'"))
    }
}

impl AssetFile {
    pub fn read_u32(&mut self) -> anyhow::Result<u32> {
        let mut buf = [0u8; 4];
        self.read_exact(&mut buf)?;
        Ok(u32::from_le_bytes(buf))
    }

    pub fn read_u16(&mut self) -> anyhow::Result<u16> {
        let mut buf = [0u8; 2];
        self.read_exact(&mut buf)?;
        Ok(u16::from_le_bytes(buf))
    }

    pub fn read_i8(&mut self) -> anyhow::Result<i8> {
        let mut buf = [0u8; 1];
        self.read_exact(&mut buf)?;
        Ok(buf[0] as i8)
    }

    pub fn read_u8(&mut self) -> anyhow::Result<u8> {
        let mut buf = [0u8; 1];
        self.read_exact(&mut buf)?;
        Ok(buf[0])
    }
}

impl Read for AssetFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

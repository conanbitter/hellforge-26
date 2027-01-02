use crate::{pan_font::convert_font, pan_image::PandoraImage};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod color;
mod pan_font;
mod pan_image;

#[derive(Parser, Debug)]
#[command(name = "Pandora")]
#[command(about = "Resource manager for Pixel Anvil", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Convert image to .pim file
    Image {
        /// input image file
        filename: PathBuf,
        #[arg(short, long)]
        /// Output .pim file
        output: PathBuf,
    },
    /// Convert font to .pfn file
    Font {
        /// input .font.yml file
        filename: PathBuf,
        #[arg(short, long)]
        /// Output .pfn file
        output: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Image { filename, output } => {
            let img = PandoraImage::load(filename)?;
            img.save(output)?;
            println!("Done!");
        }
        Command::Font { filename, output } => {
            convert_font(filename, output)?;
            println!("Done!");
        }
    }

    Ok(())
}

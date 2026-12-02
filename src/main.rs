mod core;
mod render;
mod ui;

use clap::Parser;
use std::path::PathBuf;
use std::process;

use crate::core::decoder::get_image_metadata;
use crate::core::scanner::resolve_image_targets;
use crate::ui::viewer::start_viewer;

#[derive(Parser, Debug)]
#[command(
    name = "tuimage",
    version = "0.1.0",
    about = "Offline HD TUI Image Viewer & Gallery for WezTerm (Rust)"
)]
struct Cli {
    /// Path to image file or directory (defaults to current folder)
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Start with inverted colors (negative)
    #[arg(long)]
    invert: bool,

    /// Display image metadata only without launching viewer
    #[arg(short, long)]
    info: bool,
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let targets = resolve_image_targets(&cli.path)?;

    if cli.info {
        let meta = get_image_metadata(&targets.images[targets.current_index])?;
        println!("\n🖼️  Image Metadata:");
        println!("  File:        {}", meta.file_path.display());
        println!("  Directory:   {}", targets.dir_path.display());
        println!(
            "  Gallery:     {} of {} images",
            targets.current_index + 1,
            targets.images.len()
        );
        println!("  Format:      {}", meta.format);
        println!("  Dimensions:  {} × {} px", meta.width, meta.height);
        println!("  Size:        {:.1} KB\n", meta.file_size as f64 / 1024.0);
        return Ok(());
    }

    start_viewer(&targets.images, targets.current_index, cli.invert)?;
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("\n❌ Error: {err}");
        process::exit(1);
    }
}

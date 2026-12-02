use image::ImageReader;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::normalize_path;

/// Metadata extracted from an image file without decoding the full pixel buffer.
#[derive(Debug, Clone)]
pub struct ImageMetadata {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub file_size: u64,
    pub file_path: PathBuf,
}

/// Reads image dimensions, format, and file size from disk.
pub fn get_image_metadata(file_path: &Path) -> Result<ImageMetadata, Box<dyn Error>> {
    let clean_path = normalize_path(file_path);
    let file_size = fs::metadata(&clean_path)?.len();

    let reader = ImageReader::open(&clean_path)?.with_guessed_format()?;
    let format_name = reader
        .format()
        .map(|f| format!("{f:?}").to_uppercase())
        .unwrap_or_else(|| {
            clean_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("UNKNOWN")
                .to_uppercase()
        });

    let (width, height) = reader.into_dimensions()?;

    Ok(ImageMetadata {
        width,
        height,
        format: format_name,
        file_size,
        file_path: clean_path,
    })
}

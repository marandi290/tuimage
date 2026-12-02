use std::cmp::Ordering;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::normalize_path;

const SUPPORTED_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff"];

/// Resolved gallery state from a user-supplied file or folder path.
#[derive(Debug, Clone)]
pub struct GalleryTargets {
    pub images: Vec<PathBuf>,
    pub current_index: usize,
    pub dir_path: PathBuf,
}

/// Checks whether a path has a supported image extension (case-insensitive).
pub fn is_image_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// Case-insensitive natural filename comparison so `img2.png` sorts before `img10.png`.
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ai = a.as_bytes().iter().peekable();
    let mut bi = b.as_bytes().iter().peekable();

    while let (Some(&ca), Some(&cb)) = (ai.peek(), bi.peek()) {
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let mut na: u64 = 0;
            while let Some(&&d) = ai.peek() {
                if !d.is_ascii_digit() {
                    break;
                }
                na = na.saturating_mul(10).saturating_add((d - b'0') as u64);
                ai.next();
            }
            let mut nb: u64 = 0;
            while let Some(&&d) = bi.peek() {
                if !d.is_ascii_digit() {
                    break;
                }
                nb = nb.saturating_mul(10).saturating_add((d - b'0') as u64);
                bi.next();
            }
            match na.cmp(&nb) {
                Ordering::Equal => continue,
                ord => return ord,
            }
        } else {
            let la = ca.to_ascii_lowercase();
            let lb = cb.to_ascii_lowercase();
            ai.next();
            bi.next();
            match la.cmp(&lb) {
                Ordering::Equal => continue,
                ord => return ord,
            }
        }
    }

    ai.count().cmp(&bi.count())
}

/// Scans a directory and returns sorted paths to all supported image files inside it.
pub fn scan_directory(dir_path: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut images = Vec::new();

    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && is_image_file(&path) {
            images.push(normalize_path(&path));
        }
    }

    images.sort_by(|a, b| {
        let na = a.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let nb = b.file_name().and_then(|n| n.to_str()).unwrap_or("");
        natural_cmp(na, nb)
    });

    Ok(images)
}

/// Resolves a file or directory path into a gallery list and starting index.
pub fn resolve_image_targets(input_path: &Path) -> Result<GalleryTargets, Box<dyn Error>> {
    let resolved = normalize_path(input_path);
    let meta = fs::metadata(&resolved)
        .map_err(|e| format!("Cannot access '{}': {e}", resolved.display()))?;

    if meta.is_dir() {
        let images = scan_directory(&resolved)?;
        if images.is_empty() {
            return Err(format!(
                "No supported image files found in folder: {}",
                resolved.display()
            )
            .into());
        }
        return Ok(GalleryTargets {
            images,
            current_index: 0,
            dir_path: resolved,
        });
    }

    if !is_image_file(&resolved) {
        let name = resolved
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        return Err(format!("File is not a supported image format: {name}").into());
    }

    let dir_path = resolved
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let images = scan_directory(&dir_path)?;

    if images.is_empty() {
        return Ok(GalleryTargets {
            images: vec![resolved],
            current_index: 0,
            dir_path,
        });
    }

    let current_index = images.iter().position(|p| p == &resolved).unwrap_or(0);

    Ok(GalleryTargets {
        images,
        current_index,
        dir_path,
    })
}

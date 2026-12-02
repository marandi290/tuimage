pub mod decoder;
pub mod scaler;
pub mod scanner;

use std::fs;
use std::path::{Path, PathBuf};

/// Canonicalizes a path and strips the Windows verbatim `\\?\` prefix for clean display.
pub fn normalize_path(path: &Path) -> PathBuf {
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    canonical
        .to_str()
        .and_then(|s| s.strip_prefix(r"\\?\"))
        .map(PathBuf::from)
        .unwrap_or(canonical)
}

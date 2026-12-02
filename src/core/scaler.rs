/// Terminal cell and pixel dimensions calculated to fit an image while preserving aspect ratio.
#[derive(Debug, Clone, Copy)]
pub struct ScaledDimensions {
    pub terminal_cols: u32,
    pub terminal_rows: u32,
}

/// Calculates optimal terminal columns and rows to fit an image within the given bounds.
///
/// Terminal character cells are roughly 1:2 (width is ~half of height), so each
/// terminal row holds ~2 vertical pixel units per column unit.
pub fn calculate_fit_dimensions(
    orig_width: u32,
    orig_height: u32,
    max_cols: u32,
    max_rows: u32,
) -> ScaledDimensions {
    if orig_width == 0 || orig_height == 0 {
        return ScaledDimensions {
            terminal_cols: 0,
            terminal_rows: 0,
        };
    }

    let max_pixel_w = max_cols.max(1) as f64;
    let max_pixel_h = (max_rows * 2).max(2) as f64;

    let scale = (max_pixel_w / orig_width as f64).min(max_pixel_h / orig_height as f64);

    let target_w = (orig_width as f64 * scale).round().max(1.0) as u32;
    let mut target_h = (orig_height as f64 * scale).round().max(1.0) as u32;

    if target_h % 2 != 0 {
        target_h += 1;
    }

    ScaledDimensions {
        terminal_cols: target_w,
        terminal_rows: target_h / 2,
    }
}

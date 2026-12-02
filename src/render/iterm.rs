use base64::{engine::general_purpose::STANDARD, Engine};
use image::imageops::FilterType;
use image::{ImageFormat, ImageReader};
use std::error::Error;
use std::fs;
use std::io::Cursor;

use crate::core::decoder::ImageMetadata;
use crate::core::scaler::calculate_fit_dimensions;

const MAX_TRANSFER_DIM: u32 = 2400;

/// Options controlling how an image is rendered for the terminal viewport.
#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    pub term_cols: u32,
    pub term_rows: u32,
    pub zoom: f64,
    pub offset_x: u32,
    pub offset_y: u32,
    pub inverted: bool,
}

/// Result of encoding an image frame in iTerm2 OSC 1337 format.
#[derive(Debug, Clone)]
pub struct RenderedFrame {
    pub sequence: String,
    pub offset_x: u32,
    pub offset_y: u32,
    pub max_offset_x: u32,
    pub max_offset_y: u32,
}

/// Encodes an image (with optional zoom crop, pan, and color inversion)
/// into a WezTerm-compatible iTerm2 Inline Image Protocol (OSC 1337) sequence.
pub fn render_iterm(
    meta: &ImageMetadata,
    opts: RenderOptions,
) -> Result<RenderedFrame, Box<dyn Error>> {
    let target_cols = ((opts.term_cols as f64) * opts.zoom).round().max(10.0) as u32;
    let target_rows = ((opts.term_rows as f64) * opts.zoom).round().max(5.0) as u32;

    let fit = calculate_fit_dimensions(meta.width, meta.height, target_cols, target_rows);

    let max_offset_x = fit.terminal_cols.saturating_sub(opts.term_cols);
    let max_offset_y = fit.terminal_rows.saturating_sub(opts.term_rows);
    let clamped_x = opts.offset_x.min(max_offset_x);
    let clamped_y = opts.offset_y.min(max_offset_y);

    let visible_cols = opts
        .term_cols
        .min(fit.terminal_cols.saturating_sub(clamped_x).max(1));
    let visible_rows = opts
        .term_rows
        .min(fit.terminal_rows.saturating_sub(clamped_y).max(1));

    let needs_crop =
        (max_offset_x > 0 || max_offset_y > 0) && fit.terminal_cols > 0 && fit.terminal_rows > 0;
    let within_max = meta.width <= MAX_TRANSFER_DIM && meta.height <= MAX_TRANSFER_DIM;
    let is_native_format = meta.format == "PNG" || meta.format == "JPEG";

    let image_bytes = if !needs_crop && !opts.inverted && within_max && is_native_format {
        // Fast path: send original PNG/JPEG bytes directly without re-encoding
        fs::read(&meta.file_path)?
    } else {
        let mut img = ImageReader::open(&meta.file_path)?
            .with_guessed_format()?
            .decode()?;

        if needs_crop {
            let left = (((clamped_x as f64) / (fit.terminal_cols as f64)) * (meta.width as f64))
                .floor()
                .clamp(0.0, (meta.width.saturating_sub(1)) as f64) as u32;
            let top = (((clamped_y as f64) / (fit.terminal_rows as f64)) * (meta.height as f64))
                .floor()
                .clamp(0.0, (meta.height.saturating_sub(1)) as f64) as u32;

            let crop_w = (((visible_cols as f64) / (fit.terminal_cols as f64)) * (meta.width as f64))
                .round()
                .max(1.0)
                .min((meta.width - left) as f64) as u32;
            let crop_h = (((visible_rows as f64) / (fit.terminal_rows as f64))
                * (meta.height as f64))
                .round()
                .max(1.0)
                .min((meta.height - top) as f64) as u32;

            img = img.crop_imm(left, top, crop_w, crop_h);
        }

        if opts.inverted {
            img.invert();
        }

        if img.width() > MAX_TRANSFER_DIM || img.height() > MAX_TRANSFER_DIM {
            img = img.resize(MAX_TRANSFER_DIM, MAX_TRANSFER_DIM, FilterType::Lanczos3);
        }

        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, ImageFormat::Png)?;
        buf.into_inner()
    };

    let b64 = STANDARD.encode(&image_bytes);
    let sequence = format!(
        "\x1b]1337;File=inline=1;size={};width={};height={};preserveAspectRatio=1;doNotMoveCursor=1:{}\x1b\\",
        image_bytes.len(),
        visible_cols,
        visible_rows,
        b64
    );

    Ok(RenderedFrame {
        sequence,
        offset_x: clamped_x,
        offset_y: clamped_y,
        max_offset_x,
        max_offset_y,
    })
}

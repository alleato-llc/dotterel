//! PNG: the canvas drawn with the embedded font, one integer cell per
//! character. The GUI's preview is this image, so the preview is the export.

use std::collections::HashMap;

use image::RgbaImage;

use super::ExportOptions;
use crate::color::{to_linear, to_rgb};
use crate::font::CellFont;
use crate::Canvas;

/// The canvas as pixels.
pub fn draw(canvas: &Canvas, o: &ExportOptions) -> RgbaImage {
    let font = CellFont::new(o.font_size);
    let (cw, ch) = (font.width, font.height);
    let width = (canvas.width() * cw).max(1) as u32;
    let height = (canvas.height() * ch).max(1) as u32;
    let mut img = RgbaImage::new(width, height);
    let mut shapes: HashMap<char, Vec<f32>> = HashMap::new();
    for (row_index, row) in canvas.rows().enumerate() {
        for (col, cell) in row.iter().enumerate() {
            let bg = to_linear(cell.bg.unwrap_or(o.default_bg));
            let fg = to_linear(cell.fg.unwrap_or(o.default_fg));
            let cov = shapes
                .entry(cell.ch)
                .or_insert_with(|| font.coverage(cell.ch));
            for y in 0..ch {
                for x in 0..cw {
                    let a = cov[y * cw + x];
                    let c = to_rgb([
                        bg[0] + (fg[0] - bg[0]) * a,
                        bg[1] + (fg[1] - bg[1]) * a,
                        bg[2] + (fg[2] - bg[2]) * a,
                    ]);
                    img.put_pixel(
                        (col * cw + x) as u32,
                        (row_index * ch + y) as u32,
                        image::Rgba([c.0, c.1, c.2, 255]),
                    );
                }
            }
        }
    }
    img
}

pub fn encode(canvas: &Canvas, o: &ExportOptions) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    draw(canvas, o)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("encoding a PNG in memory cannot fail");
    out.into_inner()
}

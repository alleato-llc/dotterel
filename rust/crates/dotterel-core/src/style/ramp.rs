//! A character per cell, chosen by lightness from a ramp ordered dark to bright.

use super::{painted, ramp_chars, Field, Params};
use crate::{dither, Canvas};

pub fn render(f: &Field, p: &Params) -> Canvas {
    let chars = ramp_chars(p);
    let (cols, rows) = (f.columns(), f.rows());
    let light: Vec<f32> = (0..cols * rows)
        .map(|i| f.mean_light(f.cell(i % cols, i / cols)))
        .collect();
    let levels = dither::levels(&light, cols, rows, chars.len(), p.dither);
    let cells = levels
        .iter()
        .enumerate()
        .map(|(i, &level)| painted(chars[level], f.mean_rgb(f.cell(i % cols, i / cols)), p))
        .collect();
    Canvas::from_cells(cols, rows, cells)
}

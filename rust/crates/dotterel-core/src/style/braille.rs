//! Braille: 2×4 dots per cell, lit where the (dithered) image is bright.

use super::{painted, Field, Params};
use crate::color::ColorTarget;
use crate::font::BRAILLE_DOTS;
use crate::{color, dither, Canvas};

pub fn render(f: &Field, p: &Params) -> Canvas {
    let (cols, rows) = (f.columns(), f.rows());
    let light: Vec<f32> = f.lab.iter().map(|l| l[0]).collect();
    let on = dither::levels(&light, f.w, f.h, 2, p.dither);
    let on = &on;
    let cells = (0..cols * rows)
        .map(|i| {
            let (cx, cy) = (i % cols, i / cols);
            let mut mask = 0u32;
            for (bit, &(dx, dy)) in BRAILLE_DOTS.iter().enumerate() {
                let px = (cy * 4 + dy) * f.w + cx * 2 + dx;
                if on[px] == 1 {
                    mask |= 1 << bit;
                }
            }
            let ch = if mask == 0 {
                ' '
            } else {
                char::from_u32(0x2800 + mask).expect("braille block")
            };
            let lit =
                |set: bool| f.mean_rgb(f.cell(cx, cy).filter(move |&px| (on[px] == 1) == set));
            if p.color && p.target == ColorTarget::Both {
                let mut cell = painted(ch, lit(true), p);
                cell.bg = lit(false).map(color::to_rgb);
                return cell;
            }
            let colour = match p.target {
                ColorTarget::Bg => f.mean_rgb(f.cell(cx, cy)),
                _ => lit(true).or_else(|| f.mean_rgb(f.cell(cx, cy))),
            };
            painted(ch, colour, p)
        })
        .collect();
    Canvas::from_cells(cols, rows, cells)
}

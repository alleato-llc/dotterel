//! Half blocks and the 2×N mosaics. With colour, each cell's pixels are
//! split into the two groups that best explain them (every partition is
//! tried: at most 128 for an octant), the split is the character and the
//! group means are its two colours. Without colour, pixels are dithered on
//! or off and the pattern is the character.

use rayon::prelude::*;

use super::{Field, Params};
use crate::{color, dither, Canvas, Cell};

pub fn render(f: &Field, p: &Params, char_for: impl Fn(u32) -> char + Sync) -> Canvas {
    let (cols, rows) = (f.columns(), f.rows());
    if !p.color {
        let light: Vec<f32> = f.lab.iter().map(|l| l[0]).collect();
        let on = dither::levels(&light, f.w, f.h, 2, p.dither);
        let cells = (0..cols * rows)
            .map(|i| {
                let mask = f
                    .cell(i % cols, i / cols)
                    .enumerate()
                    .fold(0u32, |m, (bit, px)| m | ((on[px] as u32) << bit));
                Cell::plain(char_for(mask))
            })
            .collect();
        return Canvas::from_cells(cols, rows, cells);
    }
    let cells = (0..cols * rows)
        .into_par_iter()
        .map(|i| {
            let px: Vec<usize> = f.cell(i % cols, i / cols).collect();
            let mask = best_split(&px.iter().map(|&j| f.lab[j]).collect::<Vec<_>>());
            let group = |set: bool| {
                f.mean_rgb(
                    px.iter()
                        .enumerate()
                        .filter(move |(bit, _)| (mask >> bit & 1 == 1) == set)
                        .map(|(_, &j)| j),
                )
            };
            if mask == 0 {
                Cell {
                    ch: ' ',
                    fg: None,
                    bg: group(false).map(color::to_rgb),
                }
            } else {
                Cell {
                    ch: char_for(mask),
                    fg: group(true).map(color::to_rgb),
                    bg: group(false).map(color::to_rgb),
                }
            }
        })
        .collect();
    Canvas::from_cells(cols, rows, cells)
}

/// The mask (bit i = pixel i in the "foreground" group) of the two-group
/// split with the least squared Oklab error; 0 when splitting does not help.
fn best_split(lab: &[[f32; 3]]) -> u32 {
    let n = lab.len();
    let total = lab
        .iter()
        .fold([0.0f32; 3], |a, l| [a[0] + l[0], a[1] + l[1], a[2] + l[2]]);
    let norm2 = |s: [f32; 3]| s[0] * s[0] + s[1] * s[1] + s[2] * s[2];
    // Minimizing the within-group error is maximizing Σ|group sum|²/size.
    let uniform = norm2(total) / n as f32;
    let (mut best, mut best_mask) = (uniform, 0u32);
    // The last pixel is always in group 0, so each split is tried once.
    for mask in 1u32..(1 << (n - 1)) {
        let mut s1 = [0.0f32; 3];
        let mut n1 = 0;
        for (bit, l) in lab.iter().enumerate() {
            if mask >> bit & 1 == 1 {
                for k in 0..3 {
                    s1[k] += l[k];
                }
                n1 += 1;
            }
        }
        let s0 = [total[0] - s1[0], total[1] - s1[1], total[2] - s1[2]];
        let score = norm2(s1) / n1 as f32 + norm2(s0) / (n - n1) as f32;
        // A split must explain visibly more than one colour does.
        if score > best + 1e-4 {
            best = score;
            best_mask = mask;
        }
    }
    best_mask
}

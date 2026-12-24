//! Line art: where a cell holds an edge, a character drawn along it; elsewhere
//! the ramp. Edges are Sobel gradients on lightness at sub-cell resolution;
//! a cell's direction is the magnitude-weighted mean of its pixels' (in
//! doubled-angle form, so opposite gradients agree on the same line).

use super::{painted, ramp_chars, Field, Params};
use crate::{dither, Canvas};

pub fn render(f: &Field, p: &Params) -> Canvas {
    let chars = ramp_chars(p);
    let (cols, rows) = (f.columns(), f.rows());
    let (w, h) = (f.w, f.h);
    let l = |x: isize, y: isize| {
        f.lab[(y.clamp(0, h as isize - 1) as usize) * w + x.clamp(0, w as isize - 1) as usize][0]
    };
    // Gradient per pixel; divided by 4 so a magnitude is a lightness step.
    let mut grad = vec![(0.0f32, 0.0f32); w * h];
    for y in 0..h as isize {
        for x in 0..w as isize {
            let gx = (l(x + 1, y - 1) + 2.0 * l(x + 1, y) + l(x + 1, y + 1)
                - l(x - 1, y - 1)
                - 2.0 * l(x - 1, y)
                - l(x - 1, y + 1))
                / 4.0;
            let gy = (l(x - 1, y + 1) + 2.0 * l(x, y + 1) + l(x + 1, y + 1)
                - l(x - 1, y - 1)
                - 2.0 * l(x, y - 1)
                - l(x + 1, y - 1))
                / 4.0;
            grad[y as usize * w + x as usize] = (gx, gy);
        }
    }
    let light: Vec<f32> = (0..cols * rows)
        .map(|i| f.mean_light(f.cell(i % cols, i / cols)))
        .collect();
    let fill = dither::levels(&light, cols, rows, chars.len(), p.dither);
    let n = f.sx * f.sy;
    let cells = (0..cols * rows)
        .map(|i| {
            let (cx, cy) = (i % cols, i / cols);
            let (mut c2, mut s2, mut count, mut row_sum) = (0.0f32, 0.0f32, 0usize, 0usize);
            for (k, px) in f.cell(cx, cy).enumerate() {
                let (gx, gy) = grad[px];
                let mag = (gx * gx + gy * gy).sqrt();
                if mag > p.edge_threshold {
                    let theta = gy.atan2(gx);
                    c2 += mag * (2.0 * theta).cos();
                    s2 += mag * (2.0 * theta).sin();
                    count += 1;
                    row_sum += k / f.sx;
                }
            }
            let colour = f.mean_rgb(f.cell(cx, cy));
            // An edge must cross a good part of the cell, not graze a corner.
            if count * 8 < n || (c2 == 0.0 && s2 == 0.0) {
                return painted(chars[fill[i]], colour, p);
            }
            // Edge direction = gradient direction + 90°, in 0..180 with y down.
            let theta = s2.atan2(c2) / 2.0;
            let phi = (theta.to_degrees() + 90.0).rem_euclid(180.0);
            let low = row_sum as f32 / count as f32 >= (f.sy as f32) * 2.0 / 3.0;
            let ch = match phi {
                a if !(22.5..157.5).contains(&a) => {
                    if low {
                        '_'
                    } else {
                        '-'
                    }
                }
                a if a < 67.5 => '\\',
                a if a < 112.5 => '|',
                _ => '/',
            };
            painted(ch, colour, p)
        })
        .collect();
    Canvas::from_cells(cols, rows, cells)
}

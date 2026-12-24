//! Glyph matching: every candidate character is drawn into a cell once and
//! scaled down to the field's `sx × sy`; each cell takes the character that
//! best matches it on two counts, both on lightness:
//!
//! - **tone**: the glyph's mean ink against the cell's mean lightness, with
//!   white meeting the densest glyph;
//! - **shape**: one minus the correlation of the glyph's ink pattern with the
//!   cell's, weighted by how much structure the cell has (a flat cell has no
//!   shape to match, so tone alone decides).
//!
//! Plain squared error does not work here: most glyphs leave the cell's top
//! and bottom empty, so it rewards `_` and descenders for inking them.
//!
//! Colour is then fitted to the chosen glyph by least squares: foreground
//! only (`pixel ≈ background + ink·(fg − background)`, then raised to full
//! brightness, since the ink already carries the tone), or both colours
//! (`pixel ≈ bg + ink·(fg − bg)`), where tone matters little because the
//! background carries it. Ties keep the earlier character, so a flat dark
//! cell stays a space.

use rayon::prelude::*;

use super::{vivid, Field, Params};
use crate::color::{self, ColorTarget};
use crate::font::CellFont;
use crate::raster::resample_gray;
use crate::{Canvas, Cell};

/// The size glyphs are drawn at before being scaled down to the field's grid.
const MATCH_SIZE: f32 = 32.0;
/// How much a perfect shape match is worth against tone.
const SHAPE_WEIGHT: f32 = 0.08;
/// A cell whose lightness varies this much (standard deviation) counts as
/// fully structured.
const STRUCTURE: f32 = 0.3;

pub fn default_chars() -> Vec<char> {
    (' '..='~').collect()
}

struct Glyph {
    ch: char,
    cov: Vec<f32>,
    mean: f32,
    /// `cov − mean`, and its length.
    centered: Vec<f32>,
    norm: f32,
    sum: f32,
    sum2: f32,
}

pub fn render(f: &Field, p: &Params) -> Canvas {
    let chars = p.chars.map(<[char]>::to_vec).unwrap_or_else(default_chars);
    let font = CellFont::new(MATCH_SIZE);
    let n = (f.sx * f.sy) as f32;
    let glyphs: Vec<Glyph> = chars
        .iter()
        .map(|&ch| {
            let cov = resample_gray(&font.coverage(ch), font.width, font.height, f.sx, f.sy);
            let sum: f32 = cov.iter().sum();
            let mean = sum / n;
            let centered: Vec<f32> = cov.iter().map(|g| g - mean).collect();
            let norm = centered.iter().map(|v| v * v).sum::<f32>().sqrt();
            let sum2 = cov.iter().map(|g| g * g).sum();
            Glyph {
                ch,
                cov,
                mean,
                centered,
                norm,
                sum,
                sum2,
            }
        })
        .collect();
    let densest = glyphs
        .iter()
        .map(|g| g.mean)
        .fold(0.0f32, f32::max)
        .max(0.05);
    let tone_weight = if p.color && p.target != ColorTarget::Fg {
        0.1
    } else {
        1.0
    };
    let (cols, rows) = (f.columns(), f.rows());
    let cells = (0..cols * rows)
        .into_par_iter()
        .map(|i| {
            let px: Vec<usize> = f.cell(i % cols, i / cols).collect();
            let t: Vec<f32> = px.iter().map(|&j| f.lab[j][0]).collect();
            let g = choose(&glyphs, &t, densest, tone_weight);
            if !p.color {
                return Cell::plain(g.ch);
            }
            let c: Vec<[f32; 3]> = px.iter().map(|&j| f.rgb[j]).collect();
            if p.target == ColorTarget::Fg {
                fit_fg(g, &c, p.background)
            } else {
                fit_both(g, &c)
            }
        })
        .collect();
    Canvas::from_cells(cols, rows, cells)
}

fn choose<'a>(glyphs: &'a [Glyph], t: &[f32], densest: f32, tone_weight: f32) -> &'a Glyph {
    let n = t.len() as f32;
    let mean = t.iter().sum::<f32>() / n;
    let centered: Vec<f32> = t.iter().map(|v| v - mean).collect();
    let norm = centered.iter().map(|v| v * v).sum::<f32>().sqrt();
    let structure = (norm / n.sqrt() / STRUCTURE).min(1.0);
    let mut best = (f32::INFINITY, &glyphs[0]);
    for g in glyphs {
        let tone = (g.mean / densest - mean).powi(2);
        let corr = if g.norm > 1e-6 && norm > 1e-6 {
            g.centered
                .iter()
                .zip(&centered)
                .map(|(a, b)| a * b)
                .sum::<f32>()
                / (g.norm * norm)
        } else {
            0.0
        };
        let score = tone_weight * tone + SHAPE_WEIGHT * structure * (1.0 - corr);
        if score < best.0 - 1e-6 {
            best = (score, g);
        }
    }
    best.1
}

fn channel(c: &[[f32; 3]], k: usize) -> impl Iterator<Item = f32> + '_ {
    c.iter().map(move |p| p[k])
}

fn fit_fg(g: &Glyph, c: &[[f32; 3]], background: [f32; 3]) -> Cell {
    if g.sum2 <= 1e-6 {
        return Cell::plain(g.ch);
    }
    let fg: [f32; 3] = std::array::from_fn(|k| {
        let gd: f32 = g
            .cov
            .iter()
            .zip(channel(c, k))
            .map(|(a, b)| a * (b - background[k]))
            .sum();
        (background[k] + gd / g.sum2).max(0.0)
    });
    let fg = vivid(fg);
    Cell {
        ch: g.ch,
        fg: Some(color::to_rgb(fg)),
        bg: None,
    }
}

fn fit_both(g: &Glyph, c: &[[f32; 3]]) -> Cell {
    let n = c.len() as f32;
    let denom = n * g.sum2 - g.sum * g.sum;
    let mut fg = [0.0f32; 3];
    let mut bg = [0.0f32; 3];
    for k in 0..3 {
        let sc: f32 = channel(c, k).sum();
        let sgc: f32 = g.cov.iter().zip(channel(c, k)).map(|(a, b)| a * b).sum();
        // Least squares for c ≈ b + s·ink.
        let s = if denom > 1e-6 {
            (n * sgc - g.sum * sc) / denom
        } else {
            0.0
        };
        bg[k] = ((sc - s * g.sum) / n).clamp(0.0, 1.0);
        fg[k] = (bg[k] + s).clamp(0.0, 1.0);
    }
    Cell {
        ch: g.ch,
        fg: (g.ch != ' ').then(|| color::to_rgb(fg)),
        bg: Some(color::to_rgb(bg)),
    }
}

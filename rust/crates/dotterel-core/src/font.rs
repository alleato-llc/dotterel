//! The embedded font (JetBrains Mono, SIL OFL 1.1; `assets/OFL.txt`) and the
//! one function that says what a character looks like in a cell: used both
//! to match glyphs and to draw PNGs, so the two always agree.
//!
//! Block elements, quadrants, sextants, octants and braille are drawn as
//! exact shapes rather than from the font (as modern terminals do): they
//! tile without seams, and no font's coverage of them matters.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::style::tables::{OCTANTS, QUADRANTS, SEXTANTS};

static FONT_BYTES: &[u8] = include_bytes!("../assets/JetBrainsMono-Regular.ttf");

/// The font's family name, for the HTML and SVG exports.
pub const FAMILY: &str = "JetBrains Mono";
/// The PNG export's default size, in pixels per em.
pub const DEFAULT_SIZE: f32 = 16.0;

pub fn bytes() -> &'static [u8] {
    FONT_BYTES
}

fn font() -> &'static fontdue::Font {
    static FONT: OnceLock<fontdue::Font> = OnceLock::new();
    FONT.get_or_init(|| {
        fontdue::Font::from_bytes(FONT_BYTES, fontdue::FontSettings::default())
            .expect("the embedded font parses")
    })
}

/// The font at one size: an integer cell and where the baseline sits in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellFont {
    pub size: f32,
    pub width: usize,
    pub height: usize,
    ascent: f32,
}

impl CellFont {
    pub fn new(size: f32) -> Self {
        let size = size.clamp(4.0, 256.0);
        let line = font()
            .horizontal_line_metrics(size)
            .expect("the embedded font has horizontal metrics");
        let advance = font().metrics('M', size).advance_width;
        CellFont {
            size,
            width: advance.round().max(1.0) as usize,
            height: (line.ascent - line.descent + line.line_gap)
                .round()
                .max(1.0) as usize,
            ascent: line.ascent,
        }
    }

    /// Width / height of a cell.
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// The baseline's distance from the top of the cell, in pixels.
    pub fn baseline(&self) -> f32 {
        self.ascent
    }

    /// The line height as a multiple of the font size (for CSS).
    pub fn line_height(&self) -> f32 {
        self.height as f32 / self.size
    }

    /// Ink coverage of `ch` in a cell, `width × height` values in 0..=1,
    /// row-major. A character the font lacks is blank.
    pub fn coverage(&self, ch: char) -> Vec<f32> {
        if let Some(shape) = shape(ch, self.width, self.height) {
            return shape;
        }
        let mut out = vec![0.0; self.width * self.height];
        if font().lookup_glyph_index(ch) == 0 {
            return out;
        }
        let (m, bitmap) = font().rasterize(ch, self.size);
        let top = (self.ascent - (m.ymin as f32 + m.height as f32)).round() as isize;
        for gy in 0..m.height {
            for gx in 0..m.width {
                let (x, y) = (m.xmin as isize + gx as isize, top + gy as isize);
                if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
                    out[y as usize * self.width + x as usize] =
                        bitmap[gy * m.width + gx] as f32 / 255.0;
                }
            }
        }
        out
    }
}

/// Whether the font (or the drawn shapes) has `ch`.
pub fn has(ch: char) -> bool {
    ch == ' ' || mosaic(ch).is_some() || braille(ch).is_some() || font().lookup_glyph_index(ch) != 0
}

/// `(rows, mask)` of a block/quadrant/sextant/octant character, on a grid
/// two cells wide.
fn mosaic(ch: char) -> Option<(usize, u32)> {
    static MAP: OnceLock<HashMap<char, (usize, u32)>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map = HashMap::new();
        // Coarsest first, so a character in several tables keeps its simplest grid.
        for (rows, table) in [(2, &QUADRANTS[..]), (3, &SEXTANTS[..]), (4, &OCTANTS[..])] {
            for (mask, &c) in table.iter().enumerate() {
                if c != ' ' {
                    map.entry(c).or_insert((rows, mask as u32));
                }
            }
        }
        map
    })
    .get(&ch)
    .copied()
}

fn braille(ch: char) -> Option<u32> {
    let c = ch as u32;
    (0x2801..=0x28FF).contains(&c).then(|| c - 0x2800)
}

/// Braille dot bit → (column, row) on the 2×4 grid.
pub const BRAILLE_DOTS: [(usize, usize); 8] = [
    (0, 0),
    (0, 1),
    (0, 2),
    (1, 0),
    (1, 1),
    (1, 2),
    (0, 3),
    (1, 3),
];

fn shape(ch: char, w: usize, h: usize) -> Option<Vec<f32>> {
    if ch == ' ' {
        return Some(vec![0.0; w * h]);
    }
    if let Some((rows, mask)) = mosaic(ch) {
        let mut out = vec![0.0; w * h];
        let split = (w as f32 / 2.0).round() as usize;
        for bit in 0..rows * 2 {
            if mask >> bit & 1 == 0 {
                continue;
            }
            let (col, row) = (bit % 2, bit / 2);
            let (x0, x1) = if col == 0 { (0, split) } else { (split, w) };
            let y0 = (h as f32 * row as f32 / rows as f32).round() as usize;
            let y1 = (h as f32 * (row + 1) as f32 / rows as f32).round() as usize;
            for y in y0..y1 {
                out[y * w + x0..y * w + x1].fill(1.0);
            }
        }
        return Some(out);
    }
    if let Some(mask) = braille(ch) {
        let mut out = vec![0.0; w * h];
        let (cw, ch_) = (w as f32 / 2.0, h as f32 / 4.0);
        let radius = 0.32 * cw.min(ch_);
        for (bit, &(col, row)) in BRAILLE_DOTS.iter().enumerate() {
            if mask >> bit & 1 == 0 {
                continue;
            }
            let (cx, cy) = ((col as f32 + 0.5) * cw, (row as f32 + 0.5) * ch_);
            for y in 0..h {
                for x in 0..w {
                    // 4×4 supersampling for a smooth edge.
                    let mut hits = 0;
                    for sy in 0..4 {
                        for sx in 0..4 {
                            let px = x as f32 + (sx as f32 + 0.5) / 4.0;
                            let py = y as f32 + (sy as f32 + 0.5) / 4.0;
                            if (px - cx).powi(2) + (py - cy).powi(2) <= radius * radius {
                                hits += 1;
                            }
                        }
                    }
                    out[y * w + x] = (out[y * w + x] + hits as f32 / 16.0).min(1.0);
                }
            }
        }
        return Some(out);
    }
    None
}

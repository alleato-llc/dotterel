//! Styles: how a cell's pixels become a character (and its colours).
//!
//! Every style reads a [`Field`] (the image resampled so each cell holds
//! `sx × sy` pixels) and writes a [`Canvas`]; none of them know about output
//! formats.

mod blocks;
mod braille;
mod edges;
mod glyph;
mod ramp;
pub mod tables;

use crate::adjust::Adjust;
use crate::color::{ColorTarget, Lin};
use crate::dither::Dither;
use crate::{color, Canvas, Cell};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Style {
    #[default]
    Ramp,
    Half,
    Quadrant,
    Sextant,
    Octant,
    Braille,
    Edges,
    Glyph,
}

/// The default characters of the ramp (and the edges style's fill), dark to bright.
pub const DEFAULT_RAMP: &str = " .:-=+*#%@";

impl Style {
    pub const ALL: [Style; 8] = [
        Style::Ramp,
        Style::Half,
        Style::Quadrant,
        Style::Sextant,
        Style::Octant,
        Style::Braille,
        Style::Edges,
        Style::Glyph,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Style::Ramp => "ramp",
            Style::Half => "half",
            Style::Quadrant => "quadrant",
            Style::Sextant => "sextant",
            Style::Octant => "octant",
            Style::Braille => "braille",
            Style::Edges => "edges",
            Style::Glyph => "glyph",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Style::Ramp => "a character per cell by brightness, from a ramp (--chars)",
            Style::Half => "half blocks: two pixels per cell, two colours",
            Style::Quadrant => "quadrant blocks: 2×2 pixels per cell, two colours",
            Style::Sextant => "sextant blocks: 2×3 pixels per cell, two colours",
            Style::Octant => "octant blocks: 2×4 pixels per cell, two colours",
            Style::Braille => "braille dots: 2×4 dots per cell",
            Style::Edges => "line art: | / - \\ _ along edges, ramp fill elsewhere",
            Style::Glyph => "the character whose shape best fits each cell (--chars)",
        }
    }

    /// What a terminal needs to show this style.
    pub fn needs(self) -> &'static str {
        match self {
            Style::Ramp | Style::Edges | Style::Glyph => "any font",
            Style::Half | Style::Quadrant => "block elements (nearly every font)",
            Style::Braille => "braille (most fonts or fallbacks)",
            Style::Sextant => "Unicode 13 sextants (some fonts)",
            Style::Octant => "Unicode 16 octants (few fonts yet)",
        }
    }

    pub fn from_name(name: &str) -> Option<Style> {
        Style::ALL
            .into_iter()
            .find(|s| s.name().eq_ignore_ascii_case(name))
    }

    /// Whether `--chars` means something for this style.
    pub fn uses_chars(self) -> bool {
        matches!(self, Style::Ramp | Style::Edges | Style::Glyph)
    }

    /// Pixels per cell, `(sx, sy)`, for cells `cell_aspect` wide per unit tall.
    pub fn subpixels(self, cell_aspect: f32) -> (usize, usize) {
        let tall = |sx: usize| ((sx as f32 / cell_aspect).round() as usize).clamp(sx, sx * 3);
        match self {
            Style::Ramp => (1, 1),
            Style::Half => (1, 2),
            Style::Quadrant => (2, 2),
            Style::Sextant => (2, 3),
            Style::Octant | Style::Braille => (2, 4),
            Style::Edges => (4, tall(4)),
            Style::Glyph => (4, tall(4)),
        }
    }

    /// The dithering used when the user asks for none in particular. Styles
    /// that reduce a cell to dots on and off need it to show any tone.
    pub fn default_dither(self, color: bool) -> Dither {
        match self {
            Style::Braille => Dither::Atkinson,
            Style::Half | Style::Quadrant | Style::Sextant | Style::Octant if !color => {
                Dither::Atkinson
            }
            _ => Dither::None,
        }
    }
}

/// The image at style resolution: `w = columns·sx`, `h = rows·sy`.
pub struct Field {
    pub w: usize,
    pub h: usize,
    pub sx: usize,
    pub sy: usize,
    /// Linear colour per pixel.
    pub rgb: Vec<Lin>,
    /// Oklab per pixel.
    pub lab: Vec<[f32; 3]>,
}

impl Field {
    pub fn columns(&self) -> usize {
        self.w / self.sx
    }

    pub fn rows(&self) -> usize {
        self.h / self.sy
    }

    /// Indices into the pixel arrays of the cell at (cx, cy), row-major.
    pub fn cell(&self, cx: usize, cy: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.sy).flat_map(move |y| {
            let row = (cy * self.sy + y) * self.w + cx * self.sx;
            row..row + self.sx
        })
    }

    pub fn mean_rgb(&self, idx: impl Iterator<Item = usize>) -> Option<Lin> {
        let (mut sum, mut n) = ([0.0f32; 3], 0);
        for i in idx {
            for k in 0..3 {
                sum[k] += self.rgb[i][k];
            }
            n += 1;
        }
        (n > 0).then(|| sum.map(|v| v / n as f32))
    }

    pub fn mean_light(&self, idx: impl Iterator<Item = usize>) -> f32 {
        let (mut sum, mut n) = (0.0, 0);
        for i in idx {
            sum += self.lab[i][0];
            n += 1;
        }
        if n == 0 {
            0.0
        } else {
            sum / n as f32
        }
    }
}

/// What a style needs besides the field.
pub struct Params<'a> {
    pub color: bool,
    pub target: ColorTarget,
    pub dither: Dither,
    /// `--chars`, or `None` for the style's default.
    pub chars: Option<&'a [char]>,
    pub edge_threshold: f32,
    /// What "no ink" is: transparency was flattened onto it.
    pub background: Lin,
    /// The adjustments, for styles that need to know about inversion.
    pub adjust: &'a Adjust,
}

pub fn render(style: Style, field: &Field, p: &Params) -> Canvas {
    match style {
        Style::Ramp => ramp::render(field, p),
        Style::Half => blocks::render(field, p, |m| [' ', '▀', '▄', '█'][m as usize]),
        Style::Quadrant => blocks::render(field, p, |m| tables::QUADRANTS[m as usize]),
        Style::Sextant => blocks::render(field, p, |m| tables::SEXTANTS[m as usize]),
        Style::Octant => blocks::render(field, p, |m| tables::OCTANTS[m as usize]),
        Style::Braille => braille::render(field, p),
        Style::Edges => edges::render(field, p),
        Style::Glyph => glyph::render(field, p),
    }
}

/// A single-colour style's cell, painted per [`ColorTarget`].
fn painted(ch: char, color: Option<Lin>, p: &Params) -> Cell {
    let mut cell = Cell::plain(ch);
    if let (true, Some(c)) = (p.color, color) {
        match p.target {
            ColorTarget::Fg => cell.fg = Some(color::to_rgb(vivid(c))),
            ColorTarget::Bg => cell.bg = Some(color::to_rgb(c)),
            ColorTarget::Both => {
                cell.fg = Some(color::to_rgb(vivid(c)));
                cell.bg = Some(color::to_rgb(c.map(|v| v * 0.4)));
            }
        }
    }
    cell
}

/// `c` at full brightness, same hue and saturation. When the character
/// already says how bright a cell is (its ink), colouring it with the cell's
/// mean darkens it twice; the ink's colour should carry only the hue.
pub(crate) fn vivid(c: Lin) -> Lin {
    let max = c[0].max(c[1]).max(c[2]);
    if max < 1e-4 {
        return [1.0, 1.0, 1.0];
    }
    c.map(|v| v / max)
}

fn ramp_chars<'a>(p: &'a Params) -> std::borrow::Cow<'a, [char]> {
    match p.chars {
        Some(c) => std::borrow::Cow::Borrowed(c),
        None => std::borrow::Cow::Owned(DEFAULT_RAMP.chars().collect()),
    }
}

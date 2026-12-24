//! The conversion: a decoded image and options in, a [`Canvas`] out.

use crate::adjust::{self, Adjust};
use crate::color::{self, ColorDepth, ColorTarget, Palette};
use crate::dither::Dither;
use crate::grid::{self, Size};
use crate::load::Image;
use crate::style::{self, Field, Params, Style};
use crate::{Canvas, Result, Rgb};

/// Everything that decides what the art looks like. Validated by
/// [`files::RenderForm::plan`](crate::files::RenderForm::plan); built
/// directly, out-of-range values are clamped rather than refused.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderOptions {
    pub style: Style,
    pub size: Size,
    /// Cell width / height.
    pub cell_aspect: f32,
    pub color: ColorDepth,
    /// Quantize to this instead of the depth's own palette.
    pub palette: Option<&'static Palette>,
    pub target: ColorTarget,
    /// `--chars`: the ramp (dark to bright) or the glyph set.
    pub chars: Option<Vec<char>>,
    pub dither: Dither,
    pub adjust: Adjust,
    /// What transparency is composited onto; also "no ink".
    pub background: Rgb,
    /// The lightness step that counts as an edge (edges style).
    pub edge_threshold: f32,
}

/// Terminal cells are about half as wide as they are tall.
pub const TERMINAL_CELL_ASPECT: f32 = 0.5;
pub const DEFAULT_EDGE_THRESHOLD: f32 = 0.15;
pub const DEFAULT_BACKGROUND: Rgb = Rgb(0, 0, 0);

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            style: Style::Ramp,
            size: Size::Width(80),
            cell_aspect: TERMINAL_CELL_ASPECT,
            color: ColorDepth::None,
            palette: None,
            target: ColorTarget::Fg,
            chars: None,
            dither: Dither::None,
            adjust: Adjust::default(),
            background: DEFAULT_BACKGROUND,
            edge_threshold: DEFAULT_EDGE_THRESHOLD,
        }
    }
}

impl RenderOptions {
    /// The palette colours are snapped to, if any.
    pub fn effective_palette(&self) -> Option<&'static Palette> {
        if !self.color.is_color() {
            return None;
        }
        self.palette.or_else(|| self.color.default_palette())
    }
}

/// The grid an image will get, `(columns, rows)`.
pub fn grid_for(image: &Image, o: &RenderOptions) -> Result<(usize, usize)> {
    grid::resolve(
        image.width(),
        image.height(),
        o.size,
        o.cell_aspect.clamp(0.1, 4.0),
    )
}

pub fn render(image: &Image, o: &RenderOptions) -> Result<Canvas> {
    let aspect = o.cell_aspect.clamp(0.1, 4.0);
    let (columns, rows) = grid_for(image, o)?;
    let (sx, sy) = o.style.subpixels(aspect);
    let resampled = image.raster().resample(columns * sx, rows * sy);
    let background = color::to_linear(o.background);
    let (rgb, lab) = adjust::prepare(resampled.flatten(background), &o.adjust);
    let field = Field {
        w: columns * sx,
        h: rows * sy,
        sx,
        sy,
        rgb,
        lab,
    };
    let params = Params {
        color: o.color.is_color(),
        target: o.target,
        dither: o.dither,
        chars: o.chars.as_deref().filter(|c| !c.is_empty()),
        edge_threshold: o.edge_threshold.max(0.0),
        background,
        adjust: &o.adjust,
    };
    let mut canvas = style::render(o.style, &field, &params);
    if let Some(palette) = o.effective_palette() {
        color::quantize(&mut canvas, palette, o.dither);
    }
    Ok(canvas)
}

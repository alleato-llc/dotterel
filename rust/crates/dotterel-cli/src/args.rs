//! The grammar. Mapping only: what a value means is decided in dotterel-core.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use dotterel_core::color::{ColorDepth, ColorTarget};
use dotterel_core::dither::Dither;
use dotterel_core::export::Format;
use dotterel_core::style::Style;
use dotterel_core::Rgb;

/// Turn an image into text art: ASCII, Unicode blocks, braille, or glyphs
/// matched to its shapes, in monochrome or colour.
#[derive(Parser, Debug)]
#[command(
    name = "dotterel",
    version,
    about,
    args_conflicts_with_subcommands = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
    #[command(flatten)]
    pub render: RenderArgs,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// List the styles and what a terminal needs to show each.
    Styles,
    /// List the built-in palettes.
    Palettes,
    /// Shape the art interactively, previewed in this terminal.
    Tui {
        /// The image to open.
        image: Option<PathBuf>,
    },
}

#[derive(Args, Debug)]
pub struct RenderArgs {
    /// The image to convert (PNG, JPEG, GIF, WebP, BMP or TIFF).
    pub image: Option<PathBuf>,

    /// How cells are drawn (see `dotterel styles`).
    #[arg(short, long, value_enum, default_value_t = StyleArg::Ramp)]
    pub style: StyleArg,
    /// Columns (default: fit the terminal, or 80 when piped).
    #[arg(short, long)]
    pub width: Option<usize>,
    /// Rows. With --width, the image is stretched to exactly this.
    #[arg(short = 'H', long)]
    pub height: Option<usize>,

    /// Colour depth (default: what the terminal supports; none when piped).
    #[arg(short, long, value_enum)]
    pub color: Option<ColorArg>,
    /// Snap colours to a named palette (see `dotterel palettes`).
    #[arg(short, long)]
    pub palette: Option<String>,
    /// What single-colour styles paint: the character, the background, or both.
    #[arg(long, value_enum, default_value_t = TargetArg::Fg)]
    pub color_target: TargetArg,

    /// Characters to use: the ramp, dark to bright (ramp, edges), or the set
    /// to match from (glyph).
    #[arg(long, allow_hyphen_values = true)]
    pub chars: Option<String>,
    /// Dithering (default: atkinson for braille and monochrome blocks, else none).
    #[arg(short, long, value_enum)]
    pub dither: Option<DitherArg>,

    /// Lightness offset, -1 to 1.
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    pub brightness: f32,
    /// Contrast, 0 to 4 (1 is unchanged).
    #[arg(long, default_value_t = 1.0)]
    pub contrast: f32,
    /// Gamma, 0.1 to 10 (above 1 lifts shadows).
    #[arg(long, default_value_t = 1.0)]
    pub gamma: f32,
    /// Saturation, 0 to 4 (0 is grayscale).
    #[arg(long, default_value_t = 1.0)]
    pub saturation: f32,
    /// Flip lightness, for dark text on a light background.
    #[arg(short, long)]
    pub invert: bool,
    /// What transparency is drawn over, as #rrggbb (default #000000).
    #[arg(long, value_parser = parse_rgb)]
    pub background: Option<Rgb>,
    /// Cell width ÷ height (default 0.5 for terminals, the font's for PNG/HTML/SVG).
    #[arg(long)]
    pub cell_aspect: Option<f32>,
    /// How strong a lightness step counts as an edge (edges style), 0 to 1.
    #[arg(long)]
    pub edge_threshold: Option<f32>,

    /// Write to a file; the format follows its extension (.txt .ans .png .html .svg).
    #[arg(short, long)]
    pub out: Option<PathBuf>,
    /// Output format, overriding the extension.
    #[arg(short, long, value_enum)]
    pub format: Option<FormatArg>,
    /// Font size in pixels for PNG, HTML and SVG.
    #[arg(long)]
    pub font_size: Option<f32>,
    /// Replace the output file if it exists.
    #[arg(long)]
    pub force: bool,
    /// Report what was written as JSON (needs --out).
    #[arg(long, requires = "out")]
    pub json: bool,
}

fn parse_rgb(s: &str) -> Result<Rgb, String> {
    Rgb::parse_hex(s).ok_or_else(|| format!("{s:?} is not a colour like #1e1e2e"))
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum StyleArg {
    Ramp,
    Half,
    Quadrant,
    Sextant,
    Octant,
    Braille,
    Edges,
    Glyph,
}

impl From<StyleArg> for Style {
    fn from(s: StyleArg) -> Style {
        match s {
            StyleArg::Ramp => Style::Ramp,
            StyleArg::Half => Style::Half,
            StyleArg::Quadrant => Style::Quadrant,
            StyleArg::Sextant => Style::Sextant,
            StyleArg::Octant => Style::Octant,
            StyleArg::Braille => Style::Braille,
            StyleArg::Edges => Style::Edges,
            StyleArg::Glyph => Style::Glyph,
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ColorArg {
    /// What the terminal supports (the default).
    Auto,
    None,
    #[value(name = "16")]
    Ansi16,
    #[value(name = "256")]
    Ansi256,
    #[value(alias = "24bit")]
    Truecolor,
}

impl ColorArg {
    pub fn depth(self) -> Option<ColorDepth> {
        match self {
            ColorArg::Auto => None,
            ColorArg::None => Some(ColorDepth::None),
            ColorArg::Ansi16 => Some(ColorDepth::Ansi16),
            ColorArg::Ansi256 => Some(ColorDepth::Ansi256),
            ColorArg::Truecolor => Some(ColorDepth::Truecolor),
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum TargetArg {
    Fg,
    Bg,
    Both,
}

impl From<TargetArg> for ColorTarget {
    fn from(t: TargetArg) -> ColorTarget {
        match t {
            TargetArg::Fg => ColorTarget::Fg,
            TargetArg::Bg => ColorTarget::Bg,
            TargetArg::Both => ColorTarget::Both,
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum DitherArg {
    None,
    #[value(alias = "fs")]
    FloydSteinberg,
    Atkinson,
    Bayer4,
    Bayer8,
}

impl From<DitherArg> for Dither {
    fn from(d: DitherArg) -> Dither {
        match d {
            DitherArg::None => Dither::None,
            DitherArg::FloydSteinberg => Dither::FloydSteinberg,
            DitherArg::Atkinson => Dither::Atkinson,
            DitherArg::Bayer4 => Dither::Bayer4,
            DitherArg::Bayer8 => Dither::Bayer8,
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum FormatArg {
    Text,
    Ansi,
    Png,
    Html,
    Svg,
}

impl From<FormatArg> for Format {
    fn from(f: FormatArg) -> Format {
        match f {
            FormatArg::Text => Format::Text,
            FormatArg::Ansi => Format::Ansi,
            FormatArg::Png => Format::Png,
            FormatArg::Html => Format::Html,
            FormatArg::Svg => Format::Svg,
        }
    }
}

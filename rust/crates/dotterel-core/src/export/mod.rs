//! Writers that turn a [`Canvas`] into an output format. One file per
//! format; none of them look at pixels.

pub mod ansi;
pub mod html;
pub mod png;
pub mod svg;
pub mod text;

use std::path::Path;

use crate::color::ColorDepth;
use crate::{Canvas, Result, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    Text,
    Ansi,
    Png,
    Html,
    Svg,
}

impl Format {
    pub const ALL: [Format; 5] = [
        Format::Text,
        Format::Ansi,
        Format::Png,
        Format::Html,
        Format::Svg,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Format::Text => "text",
            Format::Ansi => "ansi",
            Format::Png => "png",
            Format::Html => "html",
            Format::Svg => "svg",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Format::Text => "txt",
            Format::Ansi => "ans",
            Format::Png => "png",
            Format::Html => "html",
            Format::Svg => "svg",
        }
    }

    pub fn from_name(name: &str) -> Option<Format> {
        Format::ALL
            .into_iter()
            .find(|f| f.name().eq_ignore_ascii_case(name))
    }

    pub fn from_path(path: &Path) -> Option<Format> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "txt" | "text" => Format::Text,
            "ans" | "ansi" => Format::Ansi,
            "png" => Format::Png,
            "html" | "htm" => Format::Html,
            "svg" => Format::Svg,
            _ => return None,
        })
    }

    pub fn carries_color(self) -> bool {
        self != Format::Text
    }

    /// Drawn with dotterel's own font, so cells have its shape.
    pub fn is_typeset(self) -> bool {
        matches!(self, Format::Png | Format::Html | Format::Svg)
    }

    /// Bytes no terminal should be sent.
    pub fn is_binary(self) -> bool {
        self == Format::Png
    }
}

/// How cells without colours are drawn, and at what size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExportOptions {
    /// ANSI: how colours are written (truecolor, 256 or 16).
    pub depth: ColorDepth,
    /// PNG / HTML / SVG: pixels per em.
    pub font_size: f32,
    pub default_fg: Rgb,
    pub default_bg: Rgb,
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            depth: ColorDepth::Truecolor,
            font_size: crate::font::DEFAULT_SIZE,
            default_fg: Rgb(0xec, 0xec, 0xec),
            default_bg: crate::render::DEFAULT_BACKGROUND,
        }
    }
}

pub fn export(canvas: &Canvas, format: Format, o: &ExportOptions) -> Result<Vec<u8>> {
    Ok(match format {
        Format::Text => text::to_text(canvas).into_bytes(),
        Format::Ansi => ansi::to_ansi(canvas, o.depth).into_bytes(),
        Format::Png => png::encode(canvas, o),
        Format::Html => html::to_html(canvas, o).into_bytes(),
        Format::Svg => svg::to_svg(canvas, o).into_bytes(),
    })
}

/// Runs of cells in a row that share their colours: `(fg, bg, text)`.
/// A space shows no foreground, so it joins any run with its background.
pub(crate) fn runs(row: &[crate::Cell]) -> Vec<(Option<Rgb>, Option<Rgb>, String)> {
    // (fg, bg, text, whether the run has a non-space yet)
    let mut out: Vec<(Option<Rgb>, Option<Rgb>, String, bool)> = Vec::new();
    for cell in row {
        let ink = cell.ch != ' ';
        match out.last_mut() {
            Some((fg, bg, text, has_ink))
                if *bg == cell.bg && (!ink || !*has_ink || *fg == cell.fg) =>
            {
                if ink && !*has_ink {
                    *fg = cell.fg;
                    *has_ink = true;
                }
                text.push(cell.ch);
            }
            _ => out.push((
                if ink { cell.fg } else { None },
                cell.bg,
                cell.ch.to_string(),
                ink,
            )),
        }
    }
    out.into_iter().map(|(f, b, t, _)| (f, b, t)).collect()
}

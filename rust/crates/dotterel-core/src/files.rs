//! The service the frontends call. [`RenderForm::plan`] is the only place a
//! request is validated and its defaults chosen; [`render_with`] and
//! [`save_with`] do the work and own the overwrite rules.

use std::path::{Path, PathBuf};

use unicode_width::UnicodeWidthChar;

use crate::adjust::Adjust;
use crate::color::{ColorDepth, ColorTarget, Palette};
use crate::dither::Dither;
use crate::export::{self, ExportOptions, Format};
use crate::font::{self, CellFont};
use crate::grid::Size;
use crate::load::{self, Image};
use crate::render::{
    self, RenderOptions, DEFAULT_BACKGROUND, DEFAULT_EDGE_THRESHOLD, TERMINAL_CELL_ASPECT,
};
use crate::storage::{Sink, Source};
use crate::style::Style;
use crate::terminal::Terminal;
use crate::{Canvas, Error, Result, Rgb};

/// A request as a frontend received it. `None` means "you choose".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderForm {
    pub input: Option<PathBuf>,
    pub output: Option<PathBuf>,
    pub format: Option<Format>,
    pub style: Style,
    pub width: Option<usize>,
    pub height: Option<usize>,
    /// Fit within `(columns, rows)` when neither width nor height is given:
    /// an interactive preview's box.
    pub fit: Option<(usize, usize)>,
    pub color: Option<ColorDepth>,
    pub palette: Option<String>,
    pub target: ColorTarget,
    pub chars: Option<String>,
    pub dither: Option<Dither>,
    pub adjust: Adjust,
    pub background: Option<Rgb>,
    pub cell_aspect: Option<f32>,
    pub font_size: Option<f32>,
    pub edge_threshold: Option<f32>,
    /// Replace an existing output file.
    pub overwrite: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    Stdout,
    File(PathBuf),
}

/// A validated request: everything decided.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub input: PathBuf,
    pub destination: Destination,
    pub overwrite: bool,
    pub format: Format,
    pub options: RenderOptions,
    pub export: ExportOptions,
}

/// Output sizes when nothing else decides: a classic terminal width, and a
/// little wider for drawn formats.
pub const DEFAULT_COLUMNS: usize = 80;
pub const DEFAULT_TYPESET_COLUMNS: usize = 100;

fn in_range(name: &'static str, range: &'static str, lo: f32, hi: f32, value: f32) -> Result<f32> {
    if (lo..=hi).contains(&value) {
        Ok(value)
    } else {
        Err(Error::OutOfRange { name, range, value })
    }
}

impl RenderForm {
    pub fn plan(&self, terminal: &Terminal) -> Result<Plan> {
        let input = self.input.clone().ok_or(Error::NoInput)?;
        let destination = match &self.output {
            Some(path) => Destination::File(path.clone()),
            None => Destination::Stdout,
        };
        let file_format = match &self.output {
            Some(path) if self.format.is_none() => {
                Some(Format::from_path(path).ok_or_else(|| Error::UnknownExtension(path.clone()))?)
            }
            _ => None,
        };
        let known_format = self.format.or(file_format);

        let palette: Option<&'static Palette> = match &self.palette {
            Some(name) => {
                Some(Palette::named(name).ok_or_else(|| Error::UnknownPalette(name.clone()))?)
            }
            None => None,
        };
        let color = match (self.color, known_format) {
            (Some(depth), Some(Format::Text)) if depth.is_color() => {
                return Err(Error::NoColorIn {
                    format: "plain text",
                })
            }
            (Some(depth), _) => depth,
            (None, Some(Format::Text)) => ColorDepth::None,
            (None, Some(_)) => ColorDepth::Truecolor,
            // A named palette is a request for colour.
            (None, None) if palette.is_some() => match terminal.color_depth() {
                ColorDepth::None => ColorDepth::Truecolor,
                depth => depth,
            },
            (None, None) => terminal.color_depth(),
        };
        let format = known_format.unwrap_or(if color.is_color() {
            Format::Ansi
        } else {
            Format::Text
        });
        if destination == Destination::Stdout && format.is_binary() && terminal.stdout_is_tty {
            return Err(Error::NeedsFile { format: "PNG" });
        }

        let chars = match &self.chars {
            Some(s) if self.style.uses_chars() => Some(check_chars(s, self.style)?),
            _ => None,
        };
        for (name, range, lo, hi, value) in self.adjust.ranges() {
            in_range(name, range, lo, hi, value)?;
        }
        let font_size = in_range(
            "font size",
            "between 4 and 256",
            4.0,
            256.0,
            self.font_size.unwrap_or(font::DEFAULT_SIZE),
        )?;
        let cell_aspect = match self.cell_aspect {
            Some(a) => in_range("cell aspect", "between 0.1 and 4", 0.1, 4.0, a)?,
            None if format.is_typeset() => CellFont::new(font_size).aspect(),
            None => TERMINAL_CELL_ASPECT,
        };
        let edge_threshold = in_range(
            "edge threshold",
            "between 0 and 1",
            0.0,
            1.0,
            self.edge_threshold.unwrap_or(DEFAULT_EDGE_THRESHOLD),
        )?;

        let size = match (self.width, self.height) {
            (Some(columns), Some(rows)) => Size::Exact { columns, rows },
            (Some(columns), None) => Size::Width(columns),
            (None, Some(rows)) => Size::Height(rows),
            (None, None) if self.fit.is_some() => {
                let (columns, rows) = self.fit.unwrap_or_default();
                Size::Fit { columns, rows }
            }
            (None, None) => match (&destination, terminal.stdout_is_tty, terminal.size) {
                // Leave a line for the prompt.
                (Destination::Stdout, true, Some((columns, rows))) => Size::Fit {
                    columns: columns.max(1),
                    rows: rows.saturating_sub(1).max(1),
                },
                _ if format.is_typeset() => Size::Width(DEFAULT_TYPESET_COLUMNS),
                _ => Size::Width(DEFAULT_COLUMNS),
            },
        };
        if let Size::Width(0) | Size::Exact { columns: 0, .. } | Size::Fit { columns: 0, .. } = size
        {
            return Err(Error::ZeroSize("width"));
        }
        if let Size::Height(0) | Size::Exact { rows: 0, .. } | Size::Fit { rows: 0, .. } = size {
            return Err(Error::ZeroSize("height"));
        }
        if let Size::Exact { columns, rows } = size {
            crate::grid::check(columns, rows)?;
        }

        let background = self.background.unwrap_or(DEFAULT_BACKGROUND);
        let options = RenderOptions {
            style: self.style,
            size,
            cell_aspect,
            color,
            palette,
            target: self.target,
            chars,
            dither: self
                .dither
                .unwrap_or(self.style.default_dither(color.is_color())),
            adjust: self.adjust,
            background,
            edge_threshold,
        };
        let export = ExportOptions {
            depth: if color.is_color() {
                color
            } else {
                ColorDepth::Truecolor
            },
            font_size,
            default_bg: background,
            ..ExportOptions::default()
        };
        Ok(Plan {
            input,
            destination,
            overwrite: self.overwrite,
            format,
            options,
            export,
        })
    }
}

/// `--chars` made safe for a grid and a terminal: no control characters
/// (they would be escapes), one column each, and enough of them.
fn check_chars(s: &str, style: Style) -> Result<Vec<char>> {
    let mut chars: Vec<char> = s.chars().collect();
    if chars.is_empty() {
        return Err(Error::BadChars("is empty"));
    }
    if chars.iter().any(|c| c.is_control()) {
        return Err(Error::BadChars("contains a control character"));
    }
    if chars.iter().any(|c| c.width() != Some(1)) {
        return Err(Error::BadChars(
            "contains a character that is not one column wide",
        ));
    }
    match style {
        Style::Glyph => {
            let mut seen = std::collections::HashSet::new();
            chars.retain(|c| seen.insert(*c));
            if !chars.contains(&' ') {
                // A blank is always available: a flat dark cell must stay empty.
                chars.insert(0, ' ');
            }
        }
        _ if chars.len() < 2 => {
            return Err(Error::BadChars(
                "needs at least two characters, dark to bright",
            ))
        }
        _ => {}
    }
    Ok(chars)
}

/// What a render produced.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub columns: usize,
    pub rows: usize,
    pub style: Style,
    pub format: Format,
    pub color: ColorDepth,
    /// The file written, if the destination was a file.
    pub written: Option<PathBuf>,
    /// The bytes for stdout, if that was the destination.
    pub stdout: Option<Vec<u8>>,
}

/// Reads and decodes an image.
pub fn open_with(source: &dyn Source, path: &Path) -> Result<Image> {
    load::decode(&source.read(path)?)
}

/// The art for an already-decoded image.
pub fn render_image(image: &Image, plan: &Plan) -> Result<Canvas> {
    render::render(image, &plan.options)
}

/// The output bytes for a canvas.
pub fn encode(canvas: &Canvas, plan: &Plan) -> Result<Vec<u8>> {
    export::export(canvas, plan.format, &plan.export)
}

/// The whole request: read, decode, render, write.
pub fn render_with(source: &dyn Source, sink: &dyn Sink, plan: &Plan) -> Result<Outcome> {
    check_destination(sink, plan)?;
    let image = open_with(source, &plan.input)?;
    save_with(sink, &image, plan)
}

/// Render an already-decoded image and deliver it to the plan's destination.
pub fn save_with(sink: &dyn Sink, image: &Image, plan: &Plan) -> Result<Outcome> {
    check_destination(sink, plan)?;
    let canvas = render_image(image, plan)?;
    let bytes = encode(&canvas, plan)?;
    let mut outcome = Outcome {
        columns: canvas.width(),
        rows: canvas.height(),
        style: plan.options.style,
        format: plan.format,
        color: plan.options.color,
        written: None,
        stdout: None,
    };
    match &plan.destination {
        Destination::Stdout => outcome.stdout = Some(bytes),
        Destination::File(path) => {
            sink.write(path, &bytes, plan.overwrite)?;
            outcome.written = Some(path.clone());
        }
    }
    Ok(outcome)
}

/// Never the input; never an existing file without consent. Checked before
/// the work so a refusal is quick; the sink enforces no-clobber again.
fn check_destination(sink: &dyn Sink, plan: &Plan) -> Result<()> {
    if let Destination::File(path) = &plan.destination {
        if sink.same_file(path, &plan.input) {
            return Err(Error::WouldOverwriteInput(plan.input.clone()));
        }
        if !plan.overwrite && sink.exists(path) {
            return Err(Error::Exists(path.clone()));
        }
    }
    Ok(())
}

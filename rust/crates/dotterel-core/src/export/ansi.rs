//! ANSI: SGR escapes for colour, written only when a colour changes, and a
//! reset at the end of every line that used one, so nothing bleeds into the
//! prompt. The only escapes in the output are these: characters come from
//! styles and validated `--chars`, never control characters.

use std::collections::HashMap;
use std::fmt::Write;

use crate::color::palette::{ansi16, xterm256};
use crate::color::ColorDepth;
use crate::{Canvas, Rgb};

pub fn to_ansi(canvas: &Canvas, depth: ColorDepth) -> String {
    let mut out = String::new();
    let mut codes = Codes::new(depth);
    for row in canvas.rows() {
        let (mut fg, mut bg) = (None, None);
        for cell in row {
            // A space shows no foreground: keep whatever is set.
            let want_fg = if cell.ch == ' ' { fg } else { cell.fg };
            if want_fg != fg || cell.bg != bg {
                let mut sgr = Vec::new();
                if (fg.is_some() && want_fg.is_none()) || (bg.is_some() && cell.bg.is_none()) {
                    sgr.push("0".to_string());
                    fg = None;
                    bg = None;
                }
                if want_fg != fg {
                    if let Some(c) = want_fg {
                        sgr.push(codes.fg(c));
                    }
                }
                if cell.bg != bg {
                    if let Some(c) = cell.bg {
                        sgr.push(codes.bg(c));
                    }
                }
                if !sgr.is_empty() {
                    let _ = write!(out, "\x1b[{}m", sgr.join(";"));
                }
                fg = want_fg;
                bg = cell.bg;
            }
            out.push(cell.ch);
        }
        if fg.is_some() || bg.is_some() {
            out.push_str("\x1b[0m");
        }
        out.push('\n');
    }
    out
}

/// The terminal colour index `c` is written as at `depth`: 0–15 for 16
/// colours, 16–255 for 256 (the fixed cube and grays), `None` for truecolor
/// and none, which write the colour itself.
pub fn index(c: Rgb, depth: ColorDepth) -> Option<u8> {
    let lab = crate::color::to_oklab(crate::color::to_linear(c));
    match depth {
        ColorDepth::Ansi16 => Some(ansi16().nearest_index_lab(lab) as u8),
        ColorDepth::Ansi256 => Some((16 + xterm256().nearest_index_lab(lab)) as u8),
        ColorDepth::Truecolor | ColorDepth::None => None,
    }
}

struct Codes {
    depth: ColorDepth,
    cache: HashMap<Rgb, usize>,
}

impl Codes {
    fn new(depth: ColorDepth) -> Self {
        Codes {
            depth,
            cache: HashMap::new(),
        }
    }

    fn index(&mut self, c: Rgb) -> usize {
        let depth = self.depth;
        *self.cache.entry(c).or_insert_with(|| {
            let depth = if depth == ColorDepth::Ansi16 {
                depth
            } else {
                ColorDepth::Ansi256
            };
            index(c, depth).unwrap_or(0) as usize
        })
    }

    fn fg(&mut self, c: Rgb) -> String {
        match self.depth {
            ColorDepth::Truecolor | ColorDepth::None => format!("38;2;{};{};{}", c.0, c.1, c.2),
            ColorDepth::Ansi256 => format!("38;5;{}", self.index(c)),
            ColorDepth::Ansi16 => match self.index(c) {
                i @ 0..=7 => format!("{}", 30 + i),
                i => format!("{}", 90 + i - 8),
            },
        }
    }

    fn bg(&mut self, c: Rgb) -> String {
        match self.depth {
            ColorDepth::Truecolor | ColorDepth::None => format!("48;2;{};{};{}", c.0, c.1, c.2),
            ColorDepth::Ansi256 => format!("48;5;{}", self.index(c)),
            ColorDepth::Ansi16 => match self.index(c) {
                i @ 0..=7 => format!("{}", 40 + i),
                i => format!("{}", 100 + i - 8),
            },
        }
    }
}

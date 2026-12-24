//! Facts about where output goes, gathered by a frontend and judged here.

use crate::color::ColorDepth;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Terminal {
    pub stdout_is_tty: bool,
    /// `(columns, rows)`, when stdout is a terminal that says.
    pub size: Option<(usize, usize)>,
    /// `$COLORTERM`.
    pub colorterm: Option<String>,
    /// `$TERM`.
    pub term: Option<String>,
    /// `$NO_COLOR` is set and not empty (<https://no-color.org>).
    pub no_color: bool,
}

impl Terminal {
    /// The most colour this terminal is known to show. Piped output gets none,
    /// so `dotterel x.png > x.txt` is plain text unless colour is asked for.
    pub fn color_depth(&self) -> ColorDepth {
        if self.no_color || !self.stdout_is_tty {
            return ColorDepth::None;
        }
        let colorterm = self.colorterm.as_deref().unwrap_or("").to_ascii_lowercase();
        if colorterm == "truecolor" || colorterm == "24bit" {
            return ColorDepth::Truecolor;
        }
        match self.term.as_deref() {
            Some("dumb") => ColorDepth::None,
            Some(t) if t.contains("256color") || t.contains("direct") => ColorDepth::Ansi256,
            _ => ColorDepth::Ansi16,
        }
    }
}

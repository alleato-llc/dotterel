//! The sentences every frontend shows.

use crate::color::Palette;
use crate::files::Outcome;
use crate::style::Style;

/// After a render. Art sent to stdout speaks for itself.
pub fn rendered(o: &Outcome) -> Vec<String> {
    match &o.written {
        Some(path) => vec![format!(
            "Wrote {}×{} {} art to {}.",
            o.columns,
            o.rows,
            o.style.name(),
            path.display()
        )],
        None => Vec::new(),
    }
}

/// `dotterel styles`.
pub fn styles() -> Vec<String> {
    Style::ALL
        .iter()
        .map(|s| format!("{:<9} {}  [{}]", s.name(), s.description(), s.needs()))
        .collect()
}

/// `dotterel palettes`.
pub fn palettes() -> Vec<String> {
    Palette::all()
        .iter()
        .map(|p| {
            format!(
                "{:<10} {:>3} colours  {}",
                p.name,
                p.colors().len(),
                p.description
            )
        })
        .collect()
}

/// A short status line for a canvas: "120×45 cells".
pub fn size(columns: usize, rows: usize) -> String {
    format!("{columns}×{rows} cells")
}

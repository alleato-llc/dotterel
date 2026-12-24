//! Plain text: characters only, colors dropped.

use crate::Canvas;

/// The canvas as lines of text, each ending in `\n`. Trailing spaces are
/// kept so every line has the canvas's width.
pub fn to_text(canvas: &Canvas) -> String {
    let mut out = String::with_capacity((canvas.width() + 1) * canvas.height());
    for row in canvas.rows() {
        out.extend(row.iter().map(|cell| cell.ch));
        out.push('\n');
    }
    out
}

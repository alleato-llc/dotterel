//! SVG: background rectangles and text runs on the cell grid, with the font
//! embedded. As with HTML, block and mosaic characters depend on the viewer's
//! fonts.

use std::fmt::Write;

use base64::Engine;

use super::html::escape;
use super::{runs, ExportOptions};
use crate::font::{self, CellFont};
use crate::Canvas;

pub fn to_svg(canvas: &Canvas, o: &ExportOptions) -> String {
    let cell = CellFont::new(o.font_size);
    let (cw, ch) = (cell.width, cell.height);
    let (w, h) = (canvas.width() * cw, canvas.height() * ch);
    let font = base64::engine::general_purpose::STANDARD.encode(font::bytes());
    let mut body = String::new();
    for (y, row) in canvas.rows().enumerate() {
        let mut x = 0;
        for (fg, bg, text) in runs(row) {
            let len = text.chars().count();
            if let Some(c) = bg {
                let _ = write!(
                    body,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{ch}\" fill=\"{}\"/>",
                    x * cw,
                    y * ch,
                    len * cw,
                    c.hex()
                );
            }
            if !text.trim().is_empty() {
                let fill = fg
                    .map(|c| format!(" fill=\"{}\"", c.hex()))
                    .unwrap_or_default();
                let _ = write!(
                    body,
                    "<text x=\"{}\" y=\"{:.1}\" textLength=\"{}\"{fill}>{}</text>",
                    x * cw,
                    y as f32 * ch as f32 + cell.baseline(),
                    len * cw,
                    escape(&text)
                );
            }
            x += len;
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\
<style>@font-face{{font-family:\"{family}\";src:url(data:font/ttf;base64,{font}) format(\"truetype\")}}\
text{{font-family:\"{family}\",monospace;font-size:{size}px;white-space:pre;font-variant-ligatures:none}}</style>\
<rect width=\"100%\" height=\"100%\" fill=\"{bg}\"/><g fill=\"{fg}\">{body}</g></svg>\n",
        family = font::FAMILY,
        size = cell.size,
        bg = o.default_bg.hex(),
        fg = o.default_fg.hex(),
    )
}

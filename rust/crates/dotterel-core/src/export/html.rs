//! HTML: a `<pre>` of runs that share colours, with the font embedded so it
//! looks the same everywhere. Block, braille and mosaic characters come from
//! the browser's fonts, which may lack sextants and octants.

use std::fmt::Write;

use base64::Engine;

use super::{runs, ExportOptions};
use crate::font::{self, CellFont};
use crate::Canvas;

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn to_html(canvas: &Canvas, o: &ExportOptions) -> String {
    let cell = CellFont::new(o.font_size);
    let font = base64::engine::general_purpose::STANDARD.encode(font::bytes());
    let mut body = String::new();
    for row in canvas.rows() {
        for (fg, bg, text) in runs(row) {
            let mut style = String::new();
            if let Some(c) = fg {
                let _ = write!(style, "color:{};", c.hex());
            }
            if let Some(c) = bg {
                let _ = write!(style, "background:{};", c.hex());
            }
            if style.is_empty() {
                body.push_str(&escape(&text));
            } else {
                let _ = write!(body, "<span style=\"{style}\">{}</span>", escape(&text));
            }
        }
        body.push('\n');
    }
    format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>text art</title>\
<style>@font-face{{font-family:\"{family}\";src:url(data:font/ttf;base64,{font}) format(\"truetype\")}}\
body{{margin:0;background:{bg}}}\
pre{{margin:0;padding:1em;font-family:\"{family}\",monospace;font-size:{size}px;line-height:{lh};color:{fg};font-variant-ligatures:none}}\
</style></head><body><pre>{body}</pre></body></html>\n",
        family = font::FAMILY,
        bg = o.default_bg.hex(),
        fg = o.default_fg.hex(),
        size = cell.size,
        lh = cell.line_height(),
    )
}

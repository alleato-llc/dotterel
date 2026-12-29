//! Writes the Swift engine's glyph shapes: `scripts/glyph_table.py` runs it.
//! The Swift engine has no font rasterizer, so it matches against the ones
//! this engine drew: the inked box of each printable ASCII character at the
//! size matching uses.
use base64::Engine;
use dotterel_core::font::CellFont;

fn main() {
    let font = CellFont::new(32.0);
    let mut bytes = vec![font.width as u8, font.height as u8];
    for ch in '!'..='~' {
        let cov = font.coverage(ch);
        let inked: Vec<(usize, usize)> = (0..cov.len())
            .filter(|&i| cov[i] > 0.0)
            .map(|i| (i % font.width, i / font.width))
            .collect();
        let x0 = inked.iter().map(|p| p.0).min().unwrap();
        let x1 = inked.iter().map(|p| p.0).max().unwrap() + 1;
        let y0 = inked.iter().map(|p| p.1).min().unwrap();
        let y1 = inked.iter().map(|p| p.1).max().unwrap() + 1;
        bytes.extend([x0, x1, y0, y1].map(|v| v as u8));
        for y in y0..y1 {
            for x in x0..x1 {
                bytes.push((cov[y * font.width + x] * 255.0).round() as u8);
            }
        }
    }
    println!(
        "{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    );
}

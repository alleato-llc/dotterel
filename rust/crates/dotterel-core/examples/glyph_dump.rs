//! Prints a character's coverage in a cell: `cargo run --example glyph_dump -- A_m`.
fn main() {
    let font = dotterel_core::font::CellFont::new(32.0);
    for ch in std::env::args()
        .nth(1)
        .unwrap_or_else(|| "A".into())
        .chars()
    {
        println!(
            "{ch:?} cell {}×{} baseline {}",
            font.width,
            font.height,
            font.baseline()
        );
        let cov = font.coverage(ch);
        for y in 0..font.height {
            let row: String = (0..font.width)
                .map(|x| match cov[y * font.width + x] {
                    v if v > 0.66 => '#',
                    v if v > 0.33 => '+',
                    v if v > 0.05 => '.',
                    _ => ' ',
                })
                .collect();
            println!("|{row}|");
        }
    }
}

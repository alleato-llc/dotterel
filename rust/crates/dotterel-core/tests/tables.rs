//! The mosaic tables and the shapes drawn for them agree: drawing the
//! character for mask m lights exactly the sub-cells in m.

use dotterel_core::font::CellFont;
use dotterel_core::style::tables::{OCTANTS, QUADRANTS, SEXTANTS};

fn lit(font: &CellFont, ch: char, rows: usize) -> u32 {
    let cov = font.coverage(ch);
    let mut mask = 0;
    for bit in 0..rows * 2 {
        let (col, row) = (bit % 2, bit / 2);
        let x = ((col as f32 + 0.5) * font.width as f32 / 2.0) as usize;
        let y = ((row as f32 + 0.5) * font.height as f32 / rows as f32) as usize;
        if cov[y * font.width + x] > 0.5 {
            mask |= 1 << bit;
        }
    }
    mask
}

#[test]
fn every_mask_draws_as_itself() {
    let font = CellFont::new(32.0);
    for (rows, table) in [(2, &QUADRANTS[..]), (3, &SEXTANTS[..]), (4, &OCTANTS[..])] {
        for (mask, &ch) in table.iter().enumerate() {
            assert_eq!(
                lit(&font, ch, rows),
                mask as u32,
                "{ch:?} (U+{:04X}) rows {rows}",
                ch as u32
            );
        }
    }
}

#[test]
fn each_table_is_one_to_one() {
    for table in [&QUADRANTS[..], &SEXTANTS[..], &OCTANTS[..]] {
        let mut seen = std::collections::HashSet::new();
        assert!(table.iter().all(|c| seen.insert(*c)));
    }
}

#[test]
fn braille_dots_land_in_their_cells() {
    let font = CellFont::new(32.0);
    // Dot 1 (top left) and dot 8 (bottom right).
    let cov = font.coverage('\u{2881}');
    let at = |col: f32, row: f32| {
        let x = ((col + 0.5) * font.width as f32 / 2.0) as usize;
        let y = ((row + 0.5) * font.height as f32 / 4.0) as usize;
        cov[y * font.width + x]
    };
    assert!(at(0.0, 0.0) > 0.5);
    assert!(at(1.0, 3.0) > 0.5);
    assert!(at(1.0, 0.0) < 0.5);
    assert!(at(0.0, 3.0) < 0.5);
}

#[test]
fn the_font_draws_ascii() {
    let font = CellFont::new(16.0);
    assert!(font.aspect() > 0.3 && font.aspect() < 0.7);
    for ch in '!'..='~' {
        assert!(font.coverage(ch).iter().any(|&v| v > 0.3), "{ch:?}");
    }
    assert!(font.coverage(' ').iter().all(|&v| v == 0.0));
}

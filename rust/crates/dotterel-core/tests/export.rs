use dotterel_core::color::ColorDepth;
use dotterel_core::export::{self, ansi, ExportOptions, Format};
use dotterel_core::font::CellFont;
use dotterel_core::{Canvas, Cell, Rgb};

fn sample() -> Canvas {
    let red = Some(Rgb(255, 0, 0));
    let blue = Some(Rgb(0, 0, 255));
    Canvas::from_cells(
        3,
        2,
        vec![
            Cell {
                ch: '<',
                fg: red,
                bg: None,
            },
            Cell {
                ch: '&',
                fg: red,
                bg: None,
            },
            Cell {
                ch: ' ',
                fg: None,
                bg: blue,
            },
            Cell::plain('a'),
            Cell::plain('b'),
            Cell::plain('c'),
        ],
    )
}

#[test]
fn ansi_writes_colour_once_per_run_and_resets_each_line() {
    let out = ansi::to_ansi(&sample(), ColorDepth::Truecolor);
    let lines: Vec<&str> = out.lines().collect();
    // The space shows no foreground, so the red is kept rather than reset.
    assert_eq!(lines[0], "\x1b[38;2;255;0;0m<&\x1b[48;2;0;0;255m \x1b[0m");
    assert_eq!(lines[1], "abc", "an uncoloured line carries no escapes");
}

#[test]
fn ansi_256_and_16_use_indexed_codes() {
    let out = ansi::to_ansi(&sample(), ColorDepth::Ansi256);
    assert!(out.starts_with("\x1b[38;5;196m"), "{out:?}");
    let out = ansi::to_ansi(&sample(), ColorDepth::Ansi16);
    assert!(out.starts_with("\x1b[91m"), "{out:?}");
    assert!(
        out.contains("\x1b[44m") || out.contains("\x1b[104m"),
        "{out:?}"
    );
}

#[test]
fn png_is_one_font_cell_per_character() {
    let o = ExportOptions::default();
    let bytes = export::export(&sample(), Format::Png, &o).unwrap();
    let img = image::load_from_memory(&bytes).unwrap();
    let cell = CellFont::new(o.font_size);
    assert_eq!(img.width() as usize, 3 * cell.width);
    assert_eq!(img.height() as usize, 2 * cell.height);
    // The blue background cell is solid blue.
    let px = img.to_rgba8().get_pixel((2 * cell.width + 1) as u32, 1).0;
    assert_eq!(px, [0, 0, 255, 255]);
}

#[test]
fn html_and_svg_escape_text_and_carry_colours() {
    let o = ExportOptions::default();
    let html = String::from_utf8(export::export(&sample(), Format::Html, &o).unwrap()).unwrap();
    assert!(
        html.contains("<span style=\"color:#ff0000;\">&lt;&amp;</span>"),
        "{html}"
    );
    assert!(html.contains("background:#0000ff"));
    assert!(html.contains("@font-face"));
    let svg = String::from_utf8(export::export(&sample(), Format::Svg, &o).unwrap()).unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("&lt;&amp;"));
    assert!(svg.contains("fill=\"#0000ff\""));
}

#[test]
fn formats_follow_extensions() {
    use std::path::Path;
    assert_eq!(Format::from_path(Path::new("a.PNG")), Some(Format::Png));
    assert_eq!(Format::from_path(Path::new("a.ans")), Some(Format::Ansi));
    assert_eq!(Format::from_path(Path::new("a.htm")), Some(Format::Html));
    assert_eq!(Format::from_path(Path::new("a.jpg")), None);
    assert_eq!(Format::from_path(Path::new("noext")), None);
}

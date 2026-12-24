mod common;

use common::{chars, draw, image};
use dotterel_core::color::{palette, ColorDepth, ColorTarget, Palette};
use dotterel_core::dither::Dither;
use dotterel_core::grid::Size;
use dotterel_core::render::RenderOptions;
use dotterel_core::style::Style;
use dotterel_fixtures::{color_bars, flat, gradient, step};

fn opts(style: Style, color: ColorDepth) -> RenderOptions {
    RenderOptions {
        style,
        color,
        size: Size::Width(24),
        ..RenderOptions::default()
    }
}

#[test]
fn every_style_fills_the_grid_it_was_asked_for() {
    let img = image(&gradient(240, 120));
    for style in Style::ALL {
        for color in ColorDepth::ALL {
            let c = draw(&img, &opts(style, color));
            assert_eq!(c.width(), 24, "{style:?} {color:?}");
            // 240×120 at 0.5 aspect: 24 columns, 6 rows.
            assert_eq!(c.height(), 6, "{style:?} {color:?}");
        }
    }
}

#[test]
fn monochrome_has_no_colours_and_colour_does() {
    let img = image(&color_bars(240, 120));
    for style in Style::ALL {
        let mono = draw(&img, &opts(style, ColorDepth::None));
        assert!(
            mono.cells()
                .iter()
                .all(|c| c.fg.is_none() && c.bg.is_none()),
            "{style:?}"
        );
        let colour = draw(&img, &opts(style, ColorDepth::Truecolor));
        assert!(
            colour
                .cells()
                .iter()
                .any(|c| c.fg.is_some() || c.bg.is_some()),
            "{style:?}"
        );
    }
}

#[test]
fn the_ramp_runs_dark_to_bright() {
    let img = image(&gradient(400, 40));
    let o = RenderOptions {
        size: Size::Width(40),
        ..RenderOptions::default()
    };
    let text = chars(&draw(&img, &o));
    let first = text.lines().next().unwrap();
    let ramp = dotterel_core::style::DEFAULT_RAMP;
    let levels: Vec<usize> = first.chars().map(|c| ramp.find(c).unwrap()).collect();
    assert!(levels.windows(2).all(|w| w[0] <= w[1]), "{first:?}");
    assert!(levels[0] <= 1, "{first:?}");
    assert_eq!(*levels.last().unwrap(), ramp.len() - 1, "{first:?}");
}

#[test]
fn a_custom_ramp_is_used_and_invert_flips_it() {
    let img = image(&flat(40, 40, [255, 255, 255]));
    let mut o = RenderOptions {
        chars: Some(vec!['a', 'b']),
        size: Size::Width(4),
        ..RenderOptions::default()
    };
    assert!(chars(&draw(&img, &o))
        .trim_end()
        .chars()
        .all(|c| c == 'b' || c == '\n'));
    o.adjust.invert = true;
    assert!(chars(&draw(&img, &o))
        .trim_end()
        .chars()
        .all(|c| c == 'a' || c == '\n'));
}

#[test]
fn block_styles_use_only_their_characters() {
    let img = image(&step(200, 200));
    let check = |style: Style, ok: &dyn Fn(char) -> bool| {
        for color in [ColorDepth::None, ColorDepth::Truecolor] {
            let c = draw(&img, &opts(style, color));
            for cell in c.cells() {
                assert!(ok(cell.ch), "{style:?} {color:?} {:?}", cell.ch);
            }
        }
    };
    check(Style::Half, &|c| " ▀▄█".contains(c));
    check(Style::Quadrant, &|c| {
        c == ' ' || ('\u{2580}'..='\u{259F}').contains(&c)
    });
    check(Style::Braille, &|c| {
        c == ' ' || ('\u{2800}'..='\u{28FF}').contains(&c)
    });
}

#[test]
fn a_two_colour_mosaic_splits_a_sharp_edge_exactly() {
    // 2 columns over a 4-pixel-wide step: each cell is one flat colour.
    // With 3 columns the middle cell straddles the edge and must split.
    let img = image(&step(300, 100));
    let o = RenderOptions {
        size: Size::Exact {
            columns: 3,
            rows: 1,
        },
        ..opts(Style::Sextant, ColorDepth::Truecolor)
    };
    let c = draw(&img, &o);
    let middle = c.get(1, 0).unwrap();
    assert_eq!(middle.ch, '▌', "{middle:?}");
    assert_eq!(middle.fg, Some(dotterel_core::Rgb(0, 0, 0)));
    assert_eq!(middle.bg, Some(dotterel_core::Rgb(255, 255, 255)));
    // The flat cells are a background colour, not a split.
    assert_eq!(c.get(0, 0).unwrap().ch, ' ');
}

#[test]
fn edges_draw_a_vertical_line_on_a_vertical_edge() {
    let img = image(&step(320, 320));
    let o = RenderOptions {
        size: Size::Width(16),
        chars: Some(vec![' ', '.']),
        ..opts(Style::Edges, ColorDepth::None)
    };
    let text = chars(&draw(&img, &o));
    for line in text.lines() {
        assert!(line.contains('|'), "{text}");
        assert!(!line.contains(['/', '\\', '-', '_']), "{text}");
    }
}

#[test]
fn glyph_matching_leaves_black_empty_and_fills_white() {
    let img = image(&step(400, 200));
    let o = RenderOptions {
        size: Size::Width(20),
        ..opts(Style::Glyph, ColorDepth::None)
    };
    let text = chars(&draw(&img, &o));
    for line in text.lines() {
        assert!(line[..8].chars().all(|c| c == ' '), "{text}");
        assert!(line.chars().skip(12).all(|c| c != ' '), "{text}");
    }
}

#[test]
fn glyph_matching_honours_its_character_set() {
    let img = image(&gradient(400, 200));
    let o = RenderOptions {
        size: Size::Width(20),
        chars: Some(vec![' ', 'o', 'O']),
        ..opts(Style::Glyph, ColorDepth::Truecolor)
    };
    let c = draw(&img, &o);
    assert!(c.cells().iter().all(|cell| " oO".contains(cell.ch)));
    assert!(c.cells().iter().any(|cell| cell.ch == 'O'));
}

#[test]
fn quantized_colours_come_from_the_palette() {
    let img = image(&color_bars(300, 150));
    for (depth, pal) in [
        (ColorDepth::Ansi16, palette::ansi16()),
        (ColorDepth::Ansi256, palette::xterm256()),
    ] {
        for dither in [Dither::None, Dither::FloydSteinberg, Dither::Bayer4] {
            let o = RenderOptions {
                dither,
                ..opts(Style::Quadrant, depth)
            };
            for cell in draw(&img, &o).cells() {
                for c in [cell.fg, cell.bg].into_iter().flatten() {
                    assert!(pal.colors().contains(&c), "{depth:?} {dither:?} {c:?}");
                }
            }
        }
    }
    let gameboy = Palette::named("gameboy").unwrap();
    let o = RenderOptions {
        palette: Some(gameboy),
        ..opts(Style::Half, ColorDepth::Truecolor)
    };
    for cell in draw(&img, &o).cells() {
        for c in [cell.fg, cell.bg].into_iter().flatten() {
            assert!(gameboy.colors().contains(&c), "{c:?}");
        }
    }
}

#[test]
fn colour_targets_paint_what_they_say() {
    let img = image(&flat(80, 80, [200, 40, 40]));
    let base = opts(Style::Ramp, ColorDepth::Truecolor);
    for (target, fg, bg) in [
        (ColorTarget::Fg, true, false),
        (ColorTarget::Bg, false, true),
        (ColorTarget::Both, true, true),
    ] {
        let c = draw(
            &img,
            &RenderOptions {
                target,
                ..base.clone()
            },
        );
        let cell = c.get(0, 0).unwrap();
        assert_eq!(cell.fg.is_some(), fg, "{target:?}");
        assert_eq!(cell.bg.is_some(), bg, "{target:?}");
    }
}

#[test]
fn transparency_is_drawn_over_the_background() {
    let png = dotterel_fixtures::png_of(&image::DynamicImage::ImageRgba8(
        dotterel_fixtures::half_transparent(200, 100),
    ));
    let img = dotterel_core::load::decode(&png).unwrap();
    let o = RenderOptions {
        size: Size::Exact {
            columns: 2,
            rows: 1,
        },
        ..opts(Style::Half, ColorDepth::Truecolor)
    };
    let c = draw(&img, &o);
    assert_eq!(c.get(0, 0).unwrap().bg, Some(dotterel_core::Rgb(0, 0, 0)));
    let blue = RenderOptions {
        background: dotterel_core::Rgb(0, 0, 255),
        ..o
    };
    assert_eq!(
        draw(&img, &blue).get(0, 0).unwrap().bg,
        Some(dotterel_core::Rgb(0, 0, 255))
    );
}

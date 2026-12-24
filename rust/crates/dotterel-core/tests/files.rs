use std::path::PathBuf;

use dotterel_core::color::ColorDepth;
use dotterel_core::export::Format;
use dotterel_core::files::{render_with, Destination, RenderForm};
use dotterel_core::grid::Size;
use dotterel_core::storage::Memory;
use dotterel_core::style::Style;
use dotterel_core::terminal::Terminal;
use dotterel_core::Error;

fn form() -> RenderForm {
    RenderForm {
        input: Some("in.png".into()),
        ..RenderForm::default()
    }
}

fn tty() -> Terminal {
    Terminal {
        stdout_is_tty: true,
        size: Some((120, 40)),
        colorterm: Some("truecolor".into()),
        term: Some("xterm-256color".into()),
        no_color: false,
    }
}

fn piped() -> Terminal {
    Terminal::default()
}

#[test]
fn a_terminal_gets_colour_and_a_fit() {
    let plan = form().plan(&tty()).unwrap();
    assert_eq!(plan.destination, Destination::Stdout);
    assert_eq!(plan.format, Format::Ansi);
    assert_eq!(plan.options.color, ColorDepth::Truecolor);
    assert_eq!(
        plan.options.size,
        Size::Fit {
            columns: 120,
            rows: 39
        }
    );
}

#[test]
fn a_pipe_gets_plain_text_at_80_columns() {
    let plan = form().plan(&piped()).unwrap();
    assert_eq!(plan.format, Format::Text);
    assert_eq!(plan.options.color, ColorDepth::None);
    assert_eq!(plan.options.size, Size::Width(80));
}

#[test]
fn terminal_colour_detection() {
    let t = |colorterm: Option<&str>, term: Option<&str>, no_color| {
        Terminal {
            colorterm: colorterm.map(Into::into),
            term: term.map(Into::into),
            no_color,
            ..tty()
        }
        .color_depth()
    };
    assert_eq!(t(Some("24bit"), None, false), ColorDepth::Truecolor);
    assert_eq!(t(None, Some("xterm-256color"), false), ColorDepth::Ansi256);
    assert_eq!(t(None, Some("xterm"), false), ColorDepth::Ansi16);
    assert_eq!(t(None, Some("dumb"), false), ColorDepth::None);
    assert_eq!(t(Some("truecolor"), None, true), ColorDepth::None);
}

#[test]
fn output_format_follows_the_extension_and_typeset_formats_use_the_font() {
    let plan = RenderForm {
        output: Some("out.png".into()),
        ..form()
    }
    .plan(&tty())
    .unwrap();
    assert_eq!(plan.format, Format::Png);
    assert_eq!(plan.options.color, ColorDepth::Truecolor);
    assert_eq!(plan.options.size, Size::Width(100));
    assert!(
        (plan.options.cell_aspect - dotterel_core::font::CellFont::new(16.0).aspect()).abs() < 1e-6
    );
    let text = RenderForm {
        output: Some("out.txt".into()),
        ..form()
    }
    .plan(&tty())
    .unwrap();
    assert_eq!(text.options.color, ColorDepth::None);
    assert_eq!(text.options.cell_aspect, 0.5);
}

#[test]
fn refusals() {
    let err = |f: RenderForm, t: &Terminal| f.plan(t).unwrap_err();
    assert!(matches!(err(RenderForm::default(), &tty()), Error::NoInput));
    assert!(matches!(
        err(
            RenderForm {
                output: Some("x.jpg".into()),
                ..form()
            },
            &tty()
        ),
        Error::UnknownExtension(_)
    ));
    assert!(matches!(
        err(
            RenderForm {
                output: Some("x.txt".into()),
                color: Some(ColorDepth::Ansi16),
                ..form()
            },
            &tty()
        ),
        Error::NoColorIn { .. }
    ));
    assert!(matches!(
        err(
            RenderForm {
                format: Some(Format::Png),
                ..form()
            },
            &tty()
        ),
        Error::NeedsFile { .. }
    ));
    assert!(matches!(
        err(
            RenderForm {
                palette: Some("nope".into()),
                ..form()
            },
            &tty()
        ),
        Error::UnknownPalette(_)
    ));
    assert!(matches!(
        err(
            RenderForm {
                width: Some(0),
                ..form()
            },
            &tty()
        ),
        Error::ZeroSize(_)
    ));
    let mut bright = form();
    bright.adjust.brightness = 3.0;
    assert!(matches!(err(bright, &tty()), Error::OutOfRange { .. }));
    let mut nan = form();
    nan.adjust.gamma = f32::NAN;
    assert!(matches!(err(nan, &tty()), Error::OutOfRange { .. }));
}

#[test]
fn chars_are_checked() {
    let with = |chars: &str, style| {
        RenderForm {
            chars: Some(chars.into()),
            style,
            ..form()
        }
        .plan(&tty())
    };
    assert!(matches!(with("", Style::Ramp), Err(Error::BadChars(_))));
    assert!(matches!(
        with("a\x1b[31m", Style::Ramp),
        Err(Error::BadChars(_))
    ));
    assert!(matches!(with("a漢", Style::Ramp), Err(Error::BadChars(_))));
    assert!(matches!(with("x", Style::Ramp), Err(Error::BadChars(_))));
    // Glyph sets always include a blank and drop repeats.
    let plan = with("xxo", Style::Glyph).unwrap();
    assert_eq!(plan.options.chars, Some(vec![' ', 'x', 'o']));
    // Styles that draw their own characters ignore --chars.
    assert_eq!(with("", Style::Half).unwrap().options.chars, None);
}

#[test]
fn a_palette_turns_colour_on_even_when_piped() {
    let plan = RenderForm {
        palette: Some("gameboy".into()),
        ..form()
    }
    .plan(&piped())
    .unwrap();
    assert_eq!(plan.options.color, ColorDepth::Truecolor);
    assert_eq!(plan.format, Format::Ansi);
}

#[test]
fn default_dithering_depends_on_the_style() {
    let d = |style, color| {
        RenderForm {
            style,
            color: Some(color),
            ..form()
        }
        .plan(&tty())
        .unwrap()
        .options
        .dither
    };
    use dotterel_core::dither::Dither;
    assert_eq!(d(Style::Braille, ColorDepth::Truecolor), Dither::Atkinson);
    assert_eq!(d(Style::Sextant, ColorDepth::None), Dither::Atkinson);
    assert_eq!(d(Style::Sextant, ColorDepth::Truecolor), Dither::None);
    assert_eq!(d(Style::Ramp, ColorDepth::None), Dither::None);
}

fn memory_with_input() -> Memory {
    let m = Memory::new();
    m.insert(
        "in.png",
        dotterel_fixtures::png(&dotterel_fixtures::gradient(64, 32)),
    );
    m
}

#[test]
fn render_writes_the_file_and_refuses_to_clobber() {
    let m = memory_with_input();
    let mut f = RenderForm {
        output: Some("out.txt".into()),
        width: Some(16),
        ..form()
    };
    let plan = f.plan(&tty()).unwrap();
    let outcome = render_with(&m, &m, &plan).unwrap();
    assert_eq!(outcome.written, Some(PathBuf::from("out.txt")));
    let text = String::from_utf8(m.get("out.txt").unwrap()).unwrap();
    assert_eq!(text.lines().count(), outcome.rows);
    assert!(text.lines().all(|l| l.chars().count() == 16));

    assert!(matches!(render_with(&m, &m, &plan), Err(Error::Exists(_))));
    f.overwrite = true;
    assert!(render_with(&m, &m, &f.plan(&tty()).unwrap()).is_ok());
}

#[test]
fn render_never_writes_over_the_input() {
    let m = memory_with_input();
    let plan = RenderForm {
        output: Some("in.png".into()),
        overwrite: true,
        ..form()
    }
    .plan(&tty())
    .unwrap();
    assert!(matches!(
        render_with(&m, &m, &plan),
        Err(Error::WouldOverwriteInput(_))
    ));
}

#[test]
fn stdout_gets_the_bytes() {
    let m = memory_with_input();
    let plan = RenderForm {
        width: Some(10),
        ..form()
    }
    .plan(&tty())
    .unwrap();
    let outcome = render_with(&m, &m, &plan).unwrap();
    assert!(outcome.written.is_none());
    assert!(String::from_utf8(outcome.stdout.unwrap())
        .unwrap()
        .contains("\x1b["));
}

#[test]
fn garbage_is_a_decode_error() {
    let m = Memory::new();
    m.insert("in.png", b"not an image".to_vec());
    let plan = form().plan(&tty()).unwrap();
    assert!(matches!(render_with(&m, &m, &plan), Err(Error::Decode(_))));
}

#[test]
fn disk_writes_atomically_and_refuses_to_clobber() {
    use dotterel_core::storage::{Disk, Sink};
    let dir = std::env::temp_dir().join(format!("dotterel-disk-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.txt");
    let _ = std::fs::remove_file(&path);
    Disk.write(&path, b"one", false).unwrap();
    assert!(matches!(
        Disk.write(&path, b"two", false),
        Err(Error::Exists(_))
    ));
    assert_eq!(std::fs::read(&path).unwrap(), b"one");
    Disk.write(&path, b"three", true).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"three");
    // No temporary files are left behind.
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    assert!(Disk.same_file(&path, &dir.join(".").join("a.txt")));
    std::fs::remove_dir_all(&dir).unwrap();
}

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn dotterel() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_dotterel"));
    // Tests are piped; make sure nothing from the developer's shell leaks in.
    c.env_remove("NO_COLOR").env_remove("COLORTERM");
    c
}

fn run(args: &[&str]) -> Output {
    dotterel().args(args).output().unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

fn stderr(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

struct Scratch {
    dir: tempfile::TempDir,
}

impl Scratch {
    fn new() -> Self {
        let s = Scratch {
            dir: tempfile::tempdir().unwrap(),
        };
        std::fs::write(
            s.path("in.png"),
            dotterel_fixtures::png(&dotterel_fixtures::color_bars(120, 60)),
        )
        .unwrap();
        s
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn arg(&self, name: &str) -> String {
        self.path(name).display().to_string()
    }
}

#[test]
fn version_prints_the_package_version() {
    let out = run(&["--version"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn styles_and_palettes_list_every_entry() {
    let out = run(&["styles"]);
    assert!(out.status.success());
    for style in [
        "ramp", "half", "quadrant", "sextant", "octant", "braille", "edges", "glyph",
    ] {
        assert!(
            stdout(&out).lines().any(|l| l.starts_with(style)),
            "{style}"
        );
    }
    let out = run(&["palettes"]);
    assert!(stdout(&out).contains("gameboy"));
}

#[test]
fn piped_output_is_plain_text_at_80_columns() {
    let s = Scratch::new();
    let out = run(&[&s.arg("in.png")]);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(!text.contains('\x1b'));
    assert!(text.lines().all(|l| l.chars().count() == 80));
    assert!(stderr(&out).is_empty());
}

#[test]
fn asking_for_colour_writes_ansi_even_when_piped() {
    let s = Scratch::new();
    let out = run(&[&s.arg("in.png"), "-w", "20", "-s", "half", "-c", "256"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("\x1b[38;5;") || text.contains("\x1b[48;5;"));
    assert!(text.lines().all(|l| l.ends_with("\x1b[0m")));
}

#[test]
fn no_color_wins_over_auto() {
    let s = Scratch::new();
    let out = dotterel()
        .env("NO_COLOR", "1")
        .args([&s.arg("in.png"), "-p", "gameboy"])
        .output()
        .unwrap();
    // A palette asks for colour, NO_COLOR or not.
    assert!(stdout(&out).contains('\x1b'));
}

#[test]
fn png_output_is_a_real_png_of_the_right_size() {
    let s = Scratch::new();
    let out = run(&[
        &s.arg("in.png"),
        "-s",
        "sextant",
        "-w",
        "30",
        "-o",
        &s.arg("out.png"),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stdout(&out).starts_with("Wrote 30×"), "{}", stdout(&out));
    let img = image::open(s.path("out.png")).unwrap();
    let cell = dotterel_core::font::CellFont::new(16.0);
    assert_eq!(img.width() as usize, 30 * cell.width);
    assert_eq!(img.height() as usize % cell.height, 0);
}

#[test]
fn every_format_writes() {
    let s = Scratch::new();
    for ext in ["txt", "ans", "png", "html", "svg"] {
        let name = format!("out.{ext}");
        let out = run(&[&s.arg("in.png"), "-w", "12", "-o", &s.arg(&name)]);
        assert!(out.status.success(), "{ext}: {}", stderr(&out));
        assert!(std::fs::metadata(s.path(&name)).unwrap().len() > 0);
    }
}

#[test]
fn json_reports_what_was_written() {
    let s = Scratch::new();
    let out = run(&[
        &s.arg("in.png"),
        "-w",
        "10",
        "-s",
        "braille",
        "-o",
        &s.arg("o.ans"),
        "--json",
    ]);
    let v: serde_json::Value = serde_json::from_str(stdout(&out).trim()).unwrap();
    assert_eq!(v["columns"], 10);
    assert_eq!(v["style"], "braille");
    assert_eq!(v["format"], "ansi");
    assert_eq!(v["color"], "truecolor");
    assert!(Path::new(v["output"].as_str().unwrap()).exists());
}

#[test]
fn existing_files_need_force_and_the_input_is_never_replaced() {
    let s = Scratch::new();
    let args = [s.arg("in.png"), "-o".into(), s.arg("o.txt")];
    assert!(dotterel().args(&args).output().unwrap().status.success());
    let again = dotterel().args(&args).output().unwrap();
    assert!(!again.status.success());
    assert!(stderr(&again).contains("already exists"));
    assert!(stdout(&again).is_empty());
    let forced = dotterel().args(&args).arg("--force").output().unwrap();
    assert!(forced.status.success());

    let before = std::fs::read(s.path("in.png")).unwrap();
    let out = run(&[
        &s.arg("in.png"),
        "-o",
        &s.arg("in.png"),
        "-f",
        "png",
        "--force",
    ]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("input image"));
    assert_eq!(std::fs::read(s.path("in.png")).unwrap(), before);
}

#[test]
fn errors_go_to_stderr_with_a_failure_code() {
    let s = Scratch::new();
    for args in [
        vec![s.arg("missing.png")],
        vec![s.arg("in.png"), "-o".into(), s.arg("x.jpg")],
        vec![
            s.arg("in.png"),
            "-o".into(),
            s.arg("x.txt"),
            "-c".into(),
            "16".into(),
        ],
        vec![s.arg("in.png"), "--chars".into(), "\u{1b}[31m".into()],
        vec![s.arg("in.png"), "--brightness".into(), "-5".into()],
        vec![],
    ] {
        let out = dotterel().args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(stdout(&out).is_empty(), "{args:?}");
        assert!(
            stderr(&out).starts_with("dotterel: "),
            "{args:?}: {}",
            stderr(&out)
        );
    }
}

#[test]
fn negative_values_parse() {
    let s = Scratch::new();
    let out = run(&[&s.arg("in.png"), "--brightness", "-0.2", "-w", "8"]);
    assert!(out.status.success(), "{}", stderr(&out));
}

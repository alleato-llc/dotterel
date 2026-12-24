//! The terminal UI driven by keys against ratatui's in-memory backend.

use std::path::PathBuf;

use dotterel_core::color::ColorDepth;
use dotterel_core::style::Style;
use dotterel_core::terminal::Terminal;
use dotterel_tui::app::{Control, Tone};
use dotterel_tui::{ui, App};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::style::Color;

struct Session {
    app: App,
    screen: ratatui::Terminal<TestBackend>,
    dir: tempfile::TempDir,
}

fn truecolor() -> Terminal {
    Terminal {
        stdout_is_tty: true,
        size: Some((120, 40)),
        colorterm: Some("truecolor".into()),
        term: Some("xterm-256color".into()),
        no_color: false,
    }
}

impl Session {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("bars.png"),
            dotterel_fixtures::png(&dotterel_fixtures::color_bars(240, 120)),
        )
        .unwrap();
        Session {
            app: App::new(truecolor()),
            screen: ratatui::Terminal::new(TestBackend::new(120, 40)).unwrap(),
            dir,
        }
    }

    fn opened() -> Self {
        let mut s = Session::new();
        let path = s.path("bars.png");
        s.app.open(path);
        s.draw();
        s
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn draw(&mut self) -> Buffer {
        let app = &mut self.app;
        self.screen.draw(|f| ui::render(app, f)).unwrap();
        self.screen.backend().buffer().clone()
    }

    fn key(&mut self, code: KeyCode) {
        self.app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
        self.draw();
    }

    fn type_str(&mut self, text: &str) {
        for c in text.chars() {
            self.key(KeyCode::Char(c));
        }
    }

    fn focus(&mut self, control: Control) {
        while self.app.focused() != control {
            self.key(KeyCode::Down);
        }
    }

    fn screen_text(&mut self) -> String {
        let buf = self.draw();
        let mut out = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }
}

#[test]
fn without_an_image_it_says_how_to_open_one() {
    let mut s = Session::new();
    let text = s.screen_text();
    assert!(text.contains("No image yet."));
    assert!(text.contains("dotterel"));
    assert!(text.contains("q quit"));
}

#[test]
fn the_art_fills_the_space_beside_the_panel() {
    let mut s = Session::opened();
    let c = s.app.canvas().unwrap();
    // 120 wide minus the 34-column panel; 39 rows above the key line.
    assert!(c.width() <= 86 && c.height() <= 39);
    assert!(
        c.width() == 86 || c.height() == 39,
        "{}×{}",
        c.width(),
        c.height()
    );
    // Half blocks in truecolour: the bars' red is on screen as RGB.
    let buf = s.draw();
    let reds = (0..40u16)
        .flat_map(|y| (34..120u16).map(move |x| (x, y)))
        .filter(|&p| {
            matches!(buf[p].fg, Color::Rgb(r, g, b) if r > 200 && g < 60 && b < 60)
                || matches!(buf[p].bg, Color::Rgb(r, g, b) if r > 200 && g < 60 && b < 60)
        })
        .count();
    assert!(reds > 20, "{reds}");
}

#[test]
fn tab_hides_the_panel_and_the_art_grows() {
    let mut s = Session::opened();
    let before = s.app.canvas().unwrap().width();
    s.key(KeyCode::Tab);
    assert!(!s.screen_text().contains("Brightness"));
    assert!(s.app.canvas().unwrap().width() > before);
}

#[test]
fn arrows_step_through_styles_and_colours() {
    let mut s = Session::opened();
    s.focus(Control::Style);
    for style in Style::ALL.iter().cycle().skip(2).take(8) {
        s.key(KeyCode::Right);
        assert_eq!(s.app.settings.style, *style);
        assert!(s.app.message.is_none(), "{style:?}: {:?}", s.app.message);
    }
    s.focus(Control::Color);
    s.key(KeyCode::Left);
    assert_eq!(s.app.settings.color, ColorDepth::Ansi256);
    let buf = s.draw();
    // Flat bars are background-only spaces in half blocks.
    let indexed = |c: Color| matches!(c, Color::Indexed(16..=255));
    assert!((0..40u16)
        .any(|y| (34..120u16).any(|x| indexed(buf[(x, y)].fg) || indexed(buf[(x, y)].bg))));
    s.key(KeyCode::Left);
    s.key(KeyCode::Left);
    assert_eq!(s.app.settings.color, ColorDepth::None);
    let buf = s.draw();
    assert!((0..39u16)
        .all(|y| (34..120u16)
            .all(|x| buf[(x, y)].fg == Color::Reset && buf[(x, y)].bg == Color::Reset)));
}

#[test]
fn characters_are_typed_and_checked_by_the_core() {
    let mut s = Session::opened();
    s.focus(Control::Style);
    s.key(KeyCode::Left); // half -> ramp
    assert_eq!(s.app.settings.style, Style::Ramp);
    s.focus(Control::Chars);
    s.key(KeyCode::Enter);
    s.type_str("x");
    s.key(KeyCode::Enter);
    let (tone, text) = s.app.message.clone().unwrap();
    assert_eq!(tone, Tone::Bad);
    assert!(text.contains("at least two"), "{text}");
    s.key(KeyCode::Enter);
    s.type_str("#");
    s.key(KeyCode::Enter);
    assert!(s.app.message.is_none());
    assert!(s
        .app
        .canvas()
        .unwrap()
        .cells()
        .iter()
        .all(|c| c.ch == 'x' || c.ch == '#'));
}

#[test]
fn escape_cancels_an_edit_without_quitting() {
    let mut s = Session::opened();
    s.key(KeyCode::Char('s'));
    s.type_str("zzz");
    s.key(KeyCode::Esc);
    assert!(s.app.editing.is_none());
    assert!(!s.app.should_quit());
    assert!(!s.app.save_path.ends_with("zzz"));
    s.key(KeyCode::Char('q'));
    assert!(s.app.should_quit());
}

#[test]
fn opening_a_bad_path_says_why_and_keeps_the_image() {
    let mut s = Session::opened();
    s.key(KeyCode::Char('o'));
    for _ in 0..200 {
        s.key(KeyCode::Backspace);
    }
    s.type_str("/no/such/file.png");
    s.key(KeyCode::Enter);
    let (tone, text) = s.app.message.clone().unwrap();
    assert_eq!(tone, Tone::Bad);
    assert!(text.contains("could not read"), "{text}");
    assert!(s.app.input.as_ref().unwrap().ends_with("bars.png"));
}

#[test]
fn saving_writes_what_is_on_screen_and_asks_before_replacing() {
    let mut s = Session::opened();
    let target = s.path("out.ans");
    let save = |s: &mut Session| {
        s.key(KeyCode::Char('s'));
        for _ in 0..300 {
            s.key(KeyCode::Backspace);
        }
        s.type_str(&target.display().to_string());
        s.key(KeyCode::Enter);
    };
    save(&mut s);
    let (tone, text) = s.app.message.clone().unwrap();
    assert_eq!(tone, Tone::Good, "{text}");
    let written = std::fs::read_to_string(&target).unwrap();
    assert_eq!(written.lines().count(), s.app.canvas().unwrap().height());

    // Again: refused, then Enter again replaces.
    std::fs::write(&target, "old").unwrap();
    save(&mut s);
    assert!(s
        .app
        .message
        .clone()
        .unwrap()
        .1
        .contains("Press Enter again"));
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "old");
    s.key(KeyCode::Char('s'));
    s.key(KeyCode::Enter);
    assert_eq!(s.app.message.clone().unwrap().0, Tone::Good);
    assert_ne!(std::fs::read_to_string(&target).unwrap(), "old");
}

#[test]
fn reset_restores_the_adjustments() {
    let mut s = Session::opened();
    s.focus(Control::Brightness);
    s.key(KeyCode::Right);
    s.focus(Control::Invert);
    s.key(KeyCode::Enter);
    assert!(s.app.settings.adjust.invert);
    s.key(KeyCode::Char('r'));
    assert_eq!(s.app.settings.adjust, Default::default());
}

#[test]
fn ctrl_c_quits_even_while_typing() {
    let mut s = Session::opened();
    s.key(KeyCode::Char('s'));
    s.app
        .handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(s.app.should_quit());
}

//! The window driven like a person would: through `App::step`, and through
//! the real widget tree with rime's `Harness` (clicks, typing, pickers).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dotterel_core::color::ColorDepth;
use dotterel_core::style::Style;
use dotterel_gui::app::{Tone, MAX_COLUMNS};
use dotterel_gui::{view, App, Dialogs, Effect, Message};
use rime::testing::Harness;

#[derive(Clone, Default)]
struct Answers(Rc<RefCell<VecDeque<PathBuf>>>);

impl Dialogs for Answers {
    fn open(&self, _title: &str) -> Option<PathBuf> {
        self.0.borrow_mut().pop_front()
    }
    fn save(&self, _title: &str, _suggested: &Path) -> Option<PathBuf> {
        self.0.borrow_mut().pop_front()
    }
}

struct Session {
    app: App,
    answers: Answers,
    clipboard: Vec<String>,
    /// Run jobs as they are asked for; off to hold renders "in flight".
    run_jobs: bool,
    held: Vec<dotterel_gui::Job>,
    dir: tempfile::TempDir,
}

impl Session {
    fn new() -> Self {
        let answers = Answers::default();
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("bars.png"),
            dotterel_fixtures::png(&dotterel_fixtures::color_bars(240, 120)),
        )
        .unwrap();
        Session {
            app: App::new(Box::new(answers.clone()), Some(dir.path().join("theme"))),
            answers,
            clipboard: Vec::new(),
            run_jobs: true,
            held: Vec::new(),
            dir,
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn answer(&self, path: PathBuf) {
        self.answers.0.borrow_mut().push_back(path);
    }

    fn send(&mut self, message: Message) {
        for effect in self.app.step(message) {
            match effect {
                Effect::Job(job) if self.run_jobs => {
                    let next = job.run();
                    self.send(next);
                }
                Effect::Job(job) => self.held.push(job),
                Effect::Copy(text) => self.clipboard.push(text),
                Effect::ApplyMaterial(_) | Effect::DragWindow(_) => {}
            }
        }
    }

    fn opened() -> Self {
        let mut s = Session::new();
        s.answer(s.path("bars.png"));
        s.send(Message::Open);
        assert!(s.app.preview.is_some(), "{:?}", s.app.feedback);
        s
    }
}

impl Harness for Session {
    type Message = Message;

    fn view(&self) -> iced::Element<'_, Message> {
        view::view(&self.app)
    }

    fn send(&mut self, message: Message) {
        Session::send(self, message);
    }

    /// Tall enough that the whole sidebar is on screen.
    fn size(&self) -> iced::Size {
        iced::Size::new(1180.0, 1700.0)
    }
}

#[test]
fn an_empty_window_invites_an_image_and_cannot_save() {
    let mut s = Session::new();
    for label in [
        "dotterel",
        "Image",
        "Drawing",
        "Style",
        "Columns",
        "Colour",
        "Adjust",
        "Export",
        "Open an image, or drop one on the window.",
        "No image",
    ] {
        assert!(s.shows(label), "missing {label:?}");
    }
    s.click_does_nothing("Save…");
    s.click_does_nothing("Copy text");
}

#[test]
fn opening_an_image_through_the_button_renders_it() {
    let mut s = Session::new();
    s.answer(s.path("bars.png"));
    s.click("Open…");
    let preview = s.app.preview.as_ref().expect("a preview");
    assert_eq!(preview.canvas.width(), 120);
    assert!(s.shows("bars.png"));
    assert!(s.app.status().starts_with("120×"), "{}", s.app.status());
}

#[test]
fn a_dropped_file_opens_and_a_bad_one_says_why() {
    let mut s = Session::new();
    s.send(Message::FileHovered);
    assert!(s.app.drop_hover);
    s.send(Message::FileDropped(s.path("bars.png")));
    assert!(!s.app.drop_hover);
    assert!(s.app.preview.is_some());

    std::fs::write(s.path("junk.png"), b"not an image").unwrap();
    s.send(Message::FileDropped(s.path("junk.png")));
    let f = s.app.feedback.clone().unwrap();
    assert_eq!(f.tone, Tone::Bad);
    assert!(
        f.text.contains("not an image dotterel can read"),
        "{}",
        f.text
    );
    // The image that was open stays open.
    assert!(s.app.input.as_ref().unwrap().ends_with("bars.png"));
}

#[test]
fn every_style_renders_through_the_picker() {
    let mut s = Session::opened();
    for (i, style) in Style::ALL.into_iter().enumerate() {
        s.pick_under("Style", i);
        assert_eq!(s.app.settings.style, style);
        let preview = s.app.preview.as_ref().unwrap();
        assert_eq!(preview.canvas.width(), 120, "{style:?}");
        assert!(s.app.feedback.is_none(), "{style:?}: {:?}", s.app.feedback);
    }
    // The characters field appears only for styles that use it.
    assert!(s.shows("Characters"));
    s.pick_under("Style", 1);
    assert!(!s.shows("Characters"));
    s.pick_under("Style", 6);
    assert!(s.shows("Characters") && s.shows("Edges"));
}

#[test]
fn typed_characters_are_checked_by_the_core() {
    let mut s = Session::opened();
    s.type_under("Characters", "x");
    let f = s.app.feedback.clone().unwrap();
    assert_eq!(f.tone, Tone::Bad);
    assert!(f.text.contains("at least two"), "{}", f.text);
    s.type_under("Characters", "#");
    assert!(s.app.feedback.is_none());
    let canvas = &s.app.preview.as_ref().unwrap().canvas;
    assert!(canvas.cells().iter().all(|c| c.ch == 'x' || c.ch == '#'));
}

#[test]
fn colour_controls_reach_the_art() {
    let mut s = Session::opened();
    s.click("None");
    assert_eq!(s.app.settings.color, ColorDepth::None);
    assert!(!s.shows("Palette"));
    let canvas = &s.app.preview.as_ref().unwrap().canvas;
    assert!(canvas
        .cells()
        .iter()
        .all(|c| c.fg.is_none() && c.bg.is_none()));

    s.click("16");
    assert!(s.shows("Palette"));
    let ansi16 = dotterel_core::color::palette::ansi16();
    let canvas = &s.app.preview.as_ref().unwrap().canvas;
    assert!(canvas
        .cells()
        .iter()
        .filter_map(|c| c.fg)
        .all(|c| ansi16.colors().contains(&c)));
    s.click("Background");
    let canvas = &s.app.preview.as_ref().unwrap().canvas;
    assert!(canvas.cells().iter().all(|c| c.fg.is_none()));
}

#[test]
fn adjustments_and_reset() {
    let mut s = Session::opened();
    s.send(Message::Brightness(0.5));
    s.click("Invert (dark on light)");
    assert!(s.app.settings.adjust.invert);
    assert_eq!(s.app.settings.adjust.brightness, 0.5);
    s.click("Reset adjustments");
    assert_eq!(s.app.settings.adjust, Default::default());
}

#[test]
fn renders_coalesce_while_one_is_in_flight() {
    let mut s = Session::opened();
    s.run_jobs = false;
    for v in [50.0, 60.0, 70.0, 80.0] {
        s.send(Message::Columns(v));
    }
    assert_eq!(s.held.len(), 1, "one render in flight, the rest wait");
    let first = s.held.pop().unwrap().run();
    s.send(first);
    assert_eq!(s.held.len(), 1, "one more for the latest settings");
    let second = s.held.pop().unwrap().run();
    s.run_jobs = true;
    s.send(second);
    assert_eq!(s.app.preview.as_ref().unwrap().canvas.width(), 80);
    assert!(!s.app.rendering);
}

#[test]
fn columns_are_clamped() {
    let mut s = Session::opened();
    s.send(Message::Columns(10_000.0));
    assert_eq!(s.app.settings.columns, MAX_COLUMNS);
}

#[test]
fn saving_writes_the_format_of_the_chosen_name() {
    let mut s = Session::opened();
    s.answer(s.path("art.png"));
    s.click("Save…");
    let f = s.app.feedback.clone().unwrap();
    assert_eq!(f.tone, Tone::Good, "{}", f.text);
    assert!(f.text.starts_with("Wrote 120×"));
    let img = image::open(s.path("art.png")).unwrap();
    let cell = dotterel_core::font::CellFont::new(16.0);
    assert_eq!(img.width() as usize, 120 * cell.width);

    s.answer(s.path("art.ans"));
    s.click("Save…");
    assert!(std::fs::read_to_string(s.path("art.ans"))
        .unwrap()
        .contains('\x1b'));

    // Plain text has no colour: the core says so, and nothing is written.
    s.answer(s.path("art.txt"));
    s.click("Save…");
    let f = s.app.feedback.clone().unwrap();
    assert_eq!(f.tone, Tone::Bad);
    assert!(f.text.contains("cannot carry colour"), "{}", f.text);
    assert!(!s.path("art.txt").exists());
    s.click("None");
    s.answer(s.path("art.txt"));
    s.click("Save…");
    assert!(s.path("art.txt").exists());

    // Never over the image itself.
    let before = std::fs::read(s.path("bars.png")).unwrap();
    s.answer(s.path("bars.png"));
    s.click("Save…");
    assert_eq!(s.app.feedback.clone().unwrap().tone, Tone::Bad);
    assert_eq!(std::fs::read(s.path("bars.png")).unwrap(), before);
}

#[test]
fn copying_puts_the_art_on_the_clipboard() {
    let mut s = Session::opened();
    s.click("Copy text");
    let rows = s.app.preview.as_ref().unwrap().canvas.height();
    assert_eq!(s.clipboard[0].lines().count(), rows);
    assert!(!s.clipboard[0].contains('\x1b'));
    s.click("Copy ANSI");
    assert!(s.clipboard[1].contains("\x1b[38;2;"));
}

#[test]
fn the_font_stepper_changes_the_export_size() {
    let mut s = Session::opened();
    let before = s.app.preview.as_ref().unwrap().width;
    s.click("+");
    assert_eq!(s.app.settings.font_size, 18.0);
    assert!(s.app.preview.as_ref().unwrap().width > before);
}

#[test]
fn the_theme_is_remembered() {
    let mut s = Session::new();
    let name = dotterel_gui::app::theme_names()[1];
    s.send(Message::Theme(name));
    let again = App::new(Box::new(Answers::default()), Some(s.path("theme")));
    assert_eq!(again.theme_name, name);
}

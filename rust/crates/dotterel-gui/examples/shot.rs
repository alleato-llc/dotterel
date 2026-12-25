//! A capture of the window for the landing page and the README, drawn
//! headless: no window opens, and nothing needs a display or a
//! screen-recording permission.
//!
//! ```sh
//! cargo run -p dotterel-gui --example shot -- <image> <out.png> <light|dark> [style] [palette]
//! ```
//!
//! The session goes through [`App::step`] and runs each job inline, so the
//! capture shows a real loaded image and a real render, not hand-set fields.
//! It renders in software (tiny-skia): the headless GPU renderer leaves the
//! preview blank, because the art is an image uploaded in the frame the
//! snapshot reads back. The window's native material is composited by macOS
//! and appears in no capture: the System appearance is drawn opaque here.
//! `scripts/site.sh` runs this; see there for the files it writes.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dotterel_gui::app::{PaletteChoice, StyleChoice};
use dotterel_gui::{view, App, Dialogs, Effect, Message};
use rime::testing;

/// The window's size in `main.rs`.
const SIZE: iced::Size = iced::Size::new(1180.0, 800.0);

/// A capture never opens a dialog.
struct NoDialogs;

impl Dialogs for NoDialogs {
    fn open(&self, _title: &str) -> Option<PathBuf> {
        None
    }
    fn save(&self, _title: &str, _suggested: &Path) -> Option<PathBuf> {
        None
    }
}

/// Apply a message and run whatever jobs it starts, to completion, inline.
fn settle(app: &mut App, message: Message) {
    let mut queue = vec![message];
    while let Some(message) = queue.pop() {
        for effect in app.step(message) {
            if let Effect::Job(job) = effect {
                queue.push(job.run());
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [image, out, appearance, rest @ ..] = args.as_slice() else {
        eprintln!("usage: shot <image> <out.png> <light|dark> [style] [palette]");
        return ExitCode::from(2);
    };

    // No theme file: a capture neither reads nor rewrites the user's choice.
    let mut app = App::new(Box::new(NoDialogs), None);
    settle(&mut app, Message::SystemAppearance(appearance == "dark"));
    if let Some(name) = rest.first() {
        let Some(style) = StyleChoice::all().into_iter().find(|s| s.0.name() == name) else {
            eprintln!("shot: unknown style {name}");
            return ExitCode::from(2);
        };
        settle(&mut app, Message::Style(style));
    }
    if let Some(name) = rest.get(1) {
        let Some(palette) = PaletteChoice::all()
            .into_iter()
            .find(|p| p.0 == Some(name.as_str()))
        else {
            eprintln!("shot: unknown palette {name}");
            return ExitCode::from(2);
        };
        settle(&mut app, Message::Palette(palette));
    }
    settle(&mut app, Message::FileDropped(PathBuf::from(image)));
    if app.preview.is_none() {
        eprintln!("shot: {image} did not render");
        return ExitCode::FAILURE;
    }

    let theme = app.palette().surface_theme(app.theme_name);
    let picture = testing::render(view::view(&app), &theme, SIZE);
    testing::write_png(Path::new(out), &picture);
    ExitCode::SUCCESS
}

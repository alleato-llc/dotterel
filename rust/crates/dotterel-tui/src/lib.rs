//! The dotterel terminal UI: the terminal is the preview. Settings on the
//! left, the art filling the rest, redrawn as you change them.
//!
//! [`App`] is the whole interface as plain state: keys go in through
//! [`App::handle_key`], a frame comes out through [`ui::render`]. Nothing in
//! it touches the terminal, so tests drive it end to end against ratatui's
//! in-memory backend. [`run`] is the thin loop that connects it to a real
//! terminal.

#![forbid(unsafe_code)]

pub mod app;
pub mod ui;

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use dotterel_core::terminal::Terminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

pub use app::{App, Control};

/// Take over the terminal and run the UI until the user quits. `terminal`
/// is what the CLI learned about it (colour support, mostly).
pub fn run(image: Option<PathBuf>, terminal: Terminal) -> io::Result<()> {
    let mut app = App::new(terminal);
    if let Some(path) = image {
        app.open(path);
    }
    let mut screen = ratatui::init();
    let result = loop {
        if let Err(e) = screen.draw(|frame| ui::render(&mut app, frame)) {
            break Err(e);
        }
        match event::poll(Duration::from_millis(250)) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) if key.kind != KeyEventKind::Release => app.handle_key(key),
                // A resize redraws at the new size on the next pass.
                Ok(_) => {}
                Err(e) => break Err(e),
            },
            Ok(false) => {}
            Err(e) => break Err(e),
        }
        if app.should_quit() {
            break Ok(());
        }
    };
    ratatui::restore();
    result
}

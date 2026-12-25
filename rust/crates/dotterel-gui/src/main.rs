//! `dotterel-gui`: the adapter between [`dotterel_gui::App`] and iced. It
//! supplies what needs a real machine: native file dialogs, a place to
//! remember the theme, and a thread to run [`Job`]s on.

// A release build on Windows is a windowed program: no console behind it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

use dotterel_gui::{native, view, App, Dialogs, Effect, Job, Message};
use iced::futures::channel::oneshot;
use iced::{Subscription, Task, Theme};

struct NativeDialogs;

impl Dialogs for NativeDialogs {
    fn open(&self, title: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(
                "Images",
                &["png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff"],
            )
            .pick_file()
    }

    fn save(&self, title: &str, suggested: &Path) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new().set_title(title);
        if let Some(name) = suggested.file_name().and_then(|n| n.to_str()) {
            dialog = dialog.set_file_name(name);
        }
        if let Some(dir) = suggested.parent().filter(|d| d.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        dialog.save_file()
    }
}

/// `$XDG_CONFIG_HOME/dotterel/theme`, or `~/.config/dotterel/theme`.
fn theme_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("dotterel").join("theme"))
}

fn appearance(mode: iced::theme::Mode) -> Message {
    Message::SystemAppearance(mode == iced::theme::Mode::Dark)
}

fn boot() -> (App, Task<Message>) {
    let mut app = App::new(Box::new(NativeDialogs), theme_file());
    let mut tasks = vec![iced::system::theme().map(appearance)];
    // `dotterel-gui picture.png` opens it straight away.
    if let Some(path) = std::env::args_os().nth(1) {
        tasks.extend(
            app.step(Message::FileDropped(path.into()))
                .into_iter()
                .map(task),
        );
    }
    (app, Task::batch(tasks))
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    Task::batch(app.step(message).into_iter().map(task))
}

fn task(effect: Effect) -> Task<Message> {
    match effect {
        Effect::Job(job) => Task::perform(run(job), |message| message),
        Effect::Copy(text) => iced::clipboard::write(text),
        // The window has opened: the app is running and this callback is on
        // the main thread, which is what AppKit needs for both.
        Effect::ApplyMaterial(id) => iced::window::run(id, |window| {
            native::set_dock_icon();
            native::apply_material(window)
        })
        .map(Message::Material),
        Effect::DragWindow(id) => iced::window::drag(id),
    }
}

/// Run a blocking job on its own thread so decoding and rendering never
/// freeze the window.
async fn run(job: Job) -> Message {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(job.run());
    });
    rx.await
        .unwrap_or_else(|_| Message::Saved(Err("the worker stopped unexpectedly".into())))
}

fn theme(app: &App) -> Theme {
    // Fields and dropdowns take the card's surface, as native forms do;
    // view() paints the window background itself.
    app.palette().surface_theme(app.theme_name)
}

fn subscription(_app: &App) -> Subscription<Message> {
    Subscription::batch([
        iced::system::theme_changes().map(appearance),
        iced::window::open_events().map(Message::WindowOpened),
        iced::event::listen_with(|event, _status, _window| match event {
            iced::Event::Window(iced::window::Event::FileHovered(_)) => Some(Message::FileHovered),
            iced::Event::Window(iced::window::Event::FilesHoveredLeft) => {
                Some(Message::FileHoverEnded)
            }
            iced::Event::Window(iced::window::Event::FileDropped(path)) => {
                Some(Message::FileDropped(path))
            }
            _ => None,
        }),
    ])
}

/// iced's clear colour: nothing when the native material shows through.
fn style(app: &App, _theme: &Theme) -> iced::theme::Style {
    let palette = app.palette();
    iced::theme::Style {
        background_color: if app.translucent() {
            iced::Color::TRANSPARENT
        } else {
            palette.bg
        },
        text_color: palette.ink,
    }
}

fn main() -> iced::Result {
    iced::application(boot, update, view::view)
        .title("dotterel")
        .theme(theme)
        .style(style)
        .subscription(subscription)
        .font(rime::icons::FONT_BYTES)
        .window(native::window_settings(
            iced::Size::new(1180.0, 800.0),
            false,
        ))
        .run()
}

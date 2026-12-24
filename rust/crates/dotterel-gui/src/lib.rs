//! The dotterel window: open an image, shape the art with the controls, see
//! it as it will be saved.
//!
//! Built on iced through `rime`, the house component kit. The split that
//! matters is in [`app`]: [`App::step`](app::App::step) is the entire
//! behaviour as a pure state transition that *returns* the work to do
//! ([`Effect`](app::Effect)) instead of doing it, so tests run a whole
//! session synchronously with no window, executor or file dialog. `main.rs`
//! turns effects into iced tasks.

// The AppKit calls that need it live in rime's `native` feature.
#![forbid(unsafe_code)]

pub mod app;
pub mod icon;
pub mod native;
pub mod view;

pub use app::{App, Dialogs, Effect, Job, Message};

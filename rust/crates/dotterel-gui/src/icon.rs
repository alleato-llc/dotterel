//! The app's icon (`assets/icon.svg`), drawn by rime's `app-icon` feature:
//! the window icon (Windows and Linux), the Dock on macOS, and the mark in
//! the window's header.

use std::sync::LazyLock;

use iced::widget::image;
use iced::window;

pub const SVG: &[u8] = include_bytes!("../assets/icon.svg");

pub fn window_icon() -> Option<window::Icon> {
    rime::app_icon::window_icon(SVG)
}

/// The icon as a PNG, `size` on a side: what AppKit takes for the Dock.
pub fn png(size: u32) -> Option<Vec<u8>> {
    rime::app_icon::png(SVG, size)
}

/// Side of the header's mark, in logical pixels.
pub const MARK: f32 = 24.0;

pub fn mark() -> Option<image::Handle> {
    static HANDLE: LazyLock<Option<image::Handle>> =
        LazyLock::new(|| rime::app_icon::handle(SVG, MARK));
    HANDLE.clone()
}

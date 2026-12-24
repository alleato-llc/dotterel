//! Looking native where iced does not reach, through rime's `native`
//! feature: on macOS a transparent, full-size-content window with the
//! traffic lights over the header and the system material behind the
//! content (no-ops elsewhere). rime holds the AppKit calls.

use iced::window;

pub use rime::native::{TRAFFIC_LIGHTS, UNIFIED_TITLE_BAR};

/// `plain` asks for an ordinary opaque window even on macOS.
pub fn window_settings(size: iced::Size, plain: bool) -> window::Settings {
    rime::native::window_settings(size, crate::icon::window_icon(), plain)
}

/// Put the system material behind the content; whether it is in place.
pub fn apply_material(window: &dyn window::Window) -> bool {
    let result = rime::native::apply_material(window);
    // The material is composited by the OS, outside anything a test sees.
    if std::env::var_os("DOTTEREL_NATIVE_LOG").is_some() {
        match &result {
            Ok(()) => eprintln!("dotterel-gui: window material applied"),
            Err(e) => eprintln!("dotterel-gui: window material unavailable: {e}"),
        }
    }
    result.is_ok()
}

pub fn set_dock_icon() {
    if let Some(png) = crate::icon::png(512) {
        rime::native::set_dock_icon(&png);
    }
}

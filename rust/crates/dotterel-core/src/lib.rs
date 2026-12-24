//! The dotterel engine: image in, [`Canvas`] of coloured characters out, and
//! exporters that write a canvas as text, ANSI, PNG, HTML or SVG.
//!
//! Two tiers, as `CLAUDE.md` describes:
//!
//! - **The engine**: [`load`] → [`render`] (grid, [`adjust`], [`dither`],
//!   [`style`], [`color`]) → [`Canvas`] → [`export`].
//! - **The application layer** the frontends call: [`files`] (the one place
//!   a request is validated, and the services), [`report`] (every sentence a
//!   frontend shows), [`storage`] (reads and writes), [`terminal`] (facts a
//!   frontend gathers about where output goes).
#![forbid(unsafe_code)]
// Colour code loops over channels `k in 0..3` while indexing several arrays
// at once; iterator chains would hide which channel is which.
#![allow(clippy::needless_range_loop)]

pub mod adjust;
pub mod canvas;
pub mod color;
pub mod dither;
pub mod error;
pub mod export;
pub mod files;
pub mod font;
pub mod grid;
pub mod load;
pub mod raster;
pub mod render;
pub mod report;
pub mod storage;
pub mod style;
pub mod terminal;

pub use canvas::{Canvas, Cell, Rgb};
pub use error::{Error, Result};

//! Everything that can go wrong, as values. The wording a user sees is the
//! `Display` text, so it is written as a sentence about their request.

use std::path::PathBuf;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no input image was given")]
    NoInput,
    #[error("could not read {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("could not write {path}: {source}")]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{0} already exists (use --force to replace it)")]
    Exists(PathBuf),
    #[error("refusing to write over the input image {0}")]
    WouldOverwriteInput(PathBuf),
    #[error("not an image dotterel can read: {0}")]
    Decode(String),
    #[error("the image is too large ({width}×{height}); the limit is {limit} pixels on a side")]
    ImageTooLarge { width: u32, height: u32, limit: u32 },
    #[error("the image is too large to decode; the limit is {limit} pixels on a side")]
    DecodeLimit { limit: u32 },
    #[error("the image is empty")]
    EmptyImage,
    #[error("{0} must be at least 1")]
    ZeroSize(&'static str),
    #[error("{columns}×{rows} cells is too large; the limit is {max_side} on a side and {max_cells} in all")]
    GridTooLarge {
        columns: usize,
        rows: usize,
        max_side: usize,
        max_cells: usize,
    },
    #[error("unknown output format for {0} (use .txt, .ans, .png, .html or .svg, or --format)")]
    UnknownExtension(PathBuf),
    #[error(
        "{format} output cannot carry colour; write .ans, .png, .html or .svg, or use --color none"
    )]
    NoColorIn { format: &'static str },
    #[error("{format} output needs a file: use -o")]
    NeedsFile { format: &'static str },
    #[error("unknown palette {0:?} (see `dotterel palettes`)")]
    UnknownPalette(String),
    #[error("--chars {0}")]
    BadChars(&'static str),
    #[error("{name} must be {range}, not {value}")]
    OutOfRange {
        name: &'static str,
        range: &'static str,
        value: f32,
    },
}

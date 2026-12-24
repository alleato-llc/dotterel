//! How many cells: a requested size, the image's shape and the cell's shape
//! become a column and row count.

use crate::{Error, Result};

/// The largest a grid may be on either side, and in all.
pub const MAX_SIDE: usize = 2_000;
pub const MAX_CELLS: usize = 1_000_000;

/// A requested size, in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// This many columns; rows follow the image's shape.
    Width(usize),
    /// This many rows; columns follow the image's shape.
    Height(usize),
    /// As large as fits in this box, keeping the image's shape.
    Fit { columns: usize, rows: usize },
    /// Exactly this, stretching the image if its shape differs.
    Exact { columns: usize, rows: usize },
}

/// Columns and rows for an image `width × height` pixels when a cell is
/// `cell_aspect` (width / height) as wide as it is tall.
pub fn resolve(
    width: usize,
    height: usize,
    size: Size,
    cell_aspect: f32,
) -> Result<(usize, usize)> {
    // Rows per column that keep the picture's shape: a cell is taller than
    // it is wide, so fewer rows than the pixel ratio suggests.
    let ratio = height as f64 / width.max(1) as f64 * cell_aspect as f64;
    let rows_for = |columns: usize| ((columns as f64 * ratio).round() as usize).max(1);
    let columns_for = |rows: usize| ((rows as f64 / ratio).round() as usize).max(1);
    let (columns, rows) = match size {
        Size::Width(0) | Size::Fit { columns: 0, .. } | Size::Exact { columns: 0, .. } => {
            return Err(Error::ZeroSize("width"))
        }
        Size::Height(0) | Size::Fit { rows: 0, .. } | Size::Exact { rows: 0, .. } => {
            return Err(Error::ZeroSize("height"))
        }
        Size::Width(columns) => (columns, rows_for(columns)),
        Size::Height(rows) => (columns_for(rows), rows),
        Size::Fit { columns, rows } => {
            if rows_for(columns) <= rows {
                (columns, rows_for(columns))
            } else {
                (columns_for(rows).min(columns), rows)
            }
        }
        Size::Exact { columns, rows } => (columns, rows),
    };
    check(columns, rows)?;
    Ok((columns, rows))
}

pub fn check(columns: usize, rows: usize) -> Result<()> {
    if columns > MAX_SIDE || rows > MAX_SIDE || columns * rows > MAX_CELLS {
        return Err(Error::GridTooLarge {
            columns,
            rows,
            max_side: MAX_SIDE,
            max_cells: MAX_CELLS,
        });
    }
    Ok(())
}

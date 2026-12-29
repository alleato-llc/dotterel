/// A requested size, in cells.
public enum GridSize: Equatable, Sendable {
    /// This many columns; rows follow the image's shape.
    case width(Int)
    /// This many rows; columns follow the image's shape.
    case height(Int)
    /// As large as fits in this box, keeping the image's shape.
    case fit(columns: Int, rows: Int)
    /// Exactly this, stretching the image if its shape differs.
    case exact(columns: Int, rows: Int)
}

enum Grid {
    /// The largest a grid may be on either side, and in all.
    static let maxSide = 2_000
    static let maxCells = 1_000_000

    /// Columns and rows for an image when a cell is `cellAspect` (width over
    /// height) as wide as it is tall.
    static func resolve(
        width: Int, height: Int, size: GridSize, cellAspect: Float
    ) throws -> (columns: Int, rows: Int) {
        // Rows per column that keep the picture's shape: a cell is taller than
        // it is wide, so fewer rows than the pixel ratio suggests.
        let ratio = Double(height) / Double(max(width, 1)) * Double(cellAspect)
        // Bounded before the conversion to Int, which traps; `check` refuses it.
        func whole(_ v: Double) -> Int { max(Int(min(v.rounded(), 1e9)), 1) }
        func rows(for columns: Int) -> Int { whole(Double(columns) * ratio) }
        func columns(for rows: Int) -> Int { whole(Double(rows) / ratio) }

        let grid: (columns: Int, rows: Int)
        switch size {
        case .width(let c):
            if c < 1 { throw DotterelError.zeroSize("width") }
            grid = (c, rows(for: c))
        case .height(let r):
            if r < 1 { throw DotterelError.zeroSize("height") }
            grid = (columns(for: r), r)
        case .fit(let c, let r):
            if c < 1 { throw DotterelError.zeroSize("width") }
            if r < 1 { throw DotterelError.zeroSize("height") }
            grid = rows(for: c) <= r ? (c, rows(for: c)) : (min(columns(for: r), c), r)
        case .exact(let c, let r):
            if c < 1 { throw DotterelError.zeroSize("width") }
            if r < 1 { throw DotterelError.zeroSize("height") }
            grid = (c, r)
        }
        if grid.columns > maxSide || grid.rows > maxSide || grid.columns * grid.rows > maxCells {
            throw DotterelError.gridTooLarge(columns: grid.columns, rows: grid.rows)
        }
        return grid
    }
}

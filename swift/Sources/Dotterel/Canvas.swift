/// An sRGB colour.
public struct RGB: Hashable, Sendable {
    public var r: UInt8
    public var g: UInt8
    public var b: UInt8

    public init(_ r: UInt8, _ g: UInt8, _ b: UInt8) {
        self.r = r
        self.g = g
        self.b = b
    }

    /// Parses `#rrggbb` or `rrggbb`.
    public init?(hex: String) {
        let digits = hex.hasPrefix("#") ? hex.dropFirst() : hex[...]
        guard digits.utf8.count == 6, digits.allSatisfy({ $0.isASCII && $0.isHexDigit }),
              let value = UInt32(digits, radix: 16) else { return nil }
        self.init(UInt8(value >> 16), UInt8(value >> 8 & 0xFF), UInt8(value & 0xFF))
    }

    /// `#rrggbb`, lowercase.
    public var hex: String {
        "#" + [r, g, b].map { ($0 < 16 ? "0" : "") + String($0, radix: 16) }.joined()
    }
}

/// One character cell. A missing colour means "the viewer's default".
public struct Cell: Hashable, Sendable {
    public var scalar: Unicode.Scalar
    public var fg: RGB?
    public var bg: RGB?

    public init(_ scalar: Unicode.Scalar, fg: RGB? = nil, bg: RGB? = nil) {
        self.scalar = scalar
        self.fg = fg
        self.bg = bg
    }

    public var character: Character { Character(scalar) }
}

/// A grid of cells, row-major: what every style draws, and all an exporter reads.
public struct Canvas: Equatable, Sendable {
    public let columns: Int
    public let rows: Int
    public internal(set) var cells: [Cell]

    public init(columns: Int, rows: Int, cells: [Cell]) {
        precondition(cells.count == columns * rows, "cells must fill the grid")
        self.columns = columns
        self.rows = rows
        self.cells = cells
    }

    /// The cell at a column and row, which must be inside the canvas.
    public subscript(column: Int, row: Int) -> Cell {
        precondition(column >= 0 && column < columns && row >= 0 && row < rows)
        return cells[row * columns + column]
    }

    /// The cells of one row, left to right.
    public func row(_ y: Int) -> ArraySlice<Cell> {
        cells[y * columns..<(y + 1) * columns]
    }
}

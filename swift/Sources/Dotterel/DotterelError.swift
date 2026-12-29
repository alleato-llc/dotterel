/// Everything that can go wrong. The wording is the Rust engine's.
public enum DotterelError: Error, Equatable, Sendable, CustomStringConvertible {
    case decode(String)
    case imageTooLarge(width: Int, height: Int, limit: Int)
    case emptyImage
    case zeroSize(String)
    case gridTooLarge(columns: Int, rows: Int)
    case badChars(String)
    /// Glyph matching here knows printable ASCII, blocks and braille only.
    case unknownGlyph(Unicode.Scalar)
    case outOfRange(name: String, range: String, value: Float)

    public var description: String {
        switch self {
        case .decode(let reason):
            "not an image dotterel can read: \(reason)"
        case .imageTooLarge(let width, let height, let limit):
            "the image is too large (\(width)×\(height)); the limit is \(limit) pixels on a side"
        case .emptyImage:
            "the image is empty"
        case .zeroSize(let side):
            "\(side) must be at least 1"
        case .gridTooLarge(let columns, let rows):
            "\(columns)×\(rows) cells is too large; the limit is \(Grid.maxSide) on a side and \(Grid.maxCells) in all"
        case .badChars(let reason):
            "--chars \(reason)"
        case .unknownGlyph(let scalar):
            "the Swift engine has no shape for \"\(scalar)\"; the glyph style takes printable ASCII, block and braille characters"
        case .outOfRange(let name, let range, let value):
            "\(name) must be \(range), not \(value)"
        }
    }
}

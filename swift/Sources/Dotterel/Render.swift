/// Everything that decides what the art looks like.
public struct RenderOptions: Sendable {
    public var style: Style
    public var size: GridSize
    /// Cell width / height. Terminal cells are about half as wide as they are tall.
    public var cellAspect: Float = 0.5
    public var color: ColorDepth
    /// Quantize to this instead of the depth's own palette.
    public var palette: Palette?
    public var target: ColorTarget = .fg
    /// The ramp (dark to bright) or the glyph set, for the styles that use one.
    public var chars: String?
    /// `nil` leaves it to the style: dots and monochrome blocks need some to
    /// show any tone.
    public var dither: Dither?
    public var adjust = Adjust()
    /// What transparency is composited onto; also "no ink".
    public var background = RGB(0, 0, 0)
    /// The lightness step that counts as an edge (edges style).
    public var edgeThreshold: Float = 0.15

    public init(style: Style = .ramp, size: GridSize = .width(80), color: ColorDepth = .truecolor) {
        self.style = style
        self.size = size
        self.color = color
    }
}

extension Picture {
    /// The grid this picture will get.
    public func grid(for options: RenderOptions) throws -> (columns: Int, rows: Int) {
        try inRange("cell aspect", "between 0.1 and 4", 0.1...4, options.cellAspect)
        return try Grid.resolve(
            width: width, height: height, size: options.size, cellAspect: options.cellAspect)
    }

    public func render(_ options: RenderOptions = RenderOptions()) throws -> Canvas {
        try options.adjust.validate()
        try inRange("edge threshold", "between 0 and 1", 0...1, options.edgeThreshold)
        let chars = try options.chars.flatMap {
            options.style.usesChars ? try checked($0, for: options.style) : nil
        }
        let (columns, rows) = try grid(for: options)
        let (sx, sy) = options.style.subpixels(cellAspect: options.cellAspect)
        let background = Color.linear(options.background)
        let flat = raster.resampled(width: columns * sx, height: rows * sy)
            .flattened(over: background)
        let (rgb, lab) = options.adjust.prepare(flat)
        let field = Field(width: columns * sx, height: rows * sy, sx: sx, sy: sy, rgb: rgb, lab: lab)
        let inColor = options.color != .none
        let dither = options.dither ?? options.style.defaultDither(color: inColor)
        var canvas = try options.style.draw(field, StyleParams(
            color: inColor, target: options.target, dither: dither, chars: chars,
            edgeThreshold: options.edgeThreshold, background: background))
        if inColor, let palette = options.palette ?? options.color.defaultPalette {
            Color.quantize(&canvas, to: palette, dither: dither)
        }
        return canvas
    }
}

/// Characters made safe for a grid and a terminal: no control characters (they
/// would be escapes), one column each, and enough of them.
private func checked(_ string: String, for style: Style) throws -> [Unicode.Scalar] {
    var chars = Array(string.unicodeScalars)
    if chars.isEmpty { throw DotterelError.badChars("is empty") }
    if chars.contains(where: { $0.properties.generalCategory == .control }) {
        throw DotterelError.badChars("contains a control character")
    }
    if chars.contains(where: { !isOneColumn($0) }) {
        throw DotterelError.badChars("contains a character that is not one column wide")
    }
    if style == .glyph {
        var seen: Set<Unicode.Scalar> = []
        chars = chars.filter { seen.insert($0).inserted }
        // A blank is always available: a flat dark cell must stay empty.
        if !seen.contains(" ") { chars.insert(" ", at: 0) }
    } else if chars.count < 2 {
        throw DotterelError.badChars("needs at least two characters, dark to bright")
    }
    return chars
}

/// Whether a terminal gives the character one column: not a combining mark or
/// other invisible, and not East Asian wide or an emoji.
private func isOneColumn(_ scalar: Unicode.Scalar) -> Bool {
    switch scalar.properties.generalCategory {
    case .nonspacingMark, .enclosingMark, .format, .lineSeparator, .paragraphSeparator:
        return false
    default:
        break
    }
    if scalar.properties.isEmojiPresentation { return false }
    return switch scalar.value {
    case 0x1100...0x115F, 0x1160...0x11FF, 0x2E80...0x303E, 0x3041...0xA4CF, 0xA960...0xA97F,
         0xAC00...0xD7A3, 0xF900...0xFAFF, 0xFE30...0xFE6F, 0xFF00...0xFF60, 0xFFE0...0xFFE6,
         0x16FE0...0x18DFF, 0x1AFF0...0x1B2FF, 0x20000...0x3FFFD: false
    default: true
    }
}

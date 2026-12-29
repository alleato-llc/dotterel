/// How a cell's pixels become a character (and its colours).
public enum Style: String, CaseIterable, Sendable {
    /// A character per cell by brightness, from a ramp.
    case ramp
    /// Half blocks: two pixels per cell, two colours.
    case half
    /// Quadrant blocks: 2×2 pixels per cell, two colours.
    case quadrant
    /// Sextant blocks: 2×3 pixels per cell, two colours. Needs a font with Unicode 13.
    case sextant
    /// Octant blocks: 2×4 pixels per cell, two colours. Needs a font with Unicode 16.
    case octant
    /// Braille dots: 2×4 dots per cell.
    case braille
    /// Line art: `| / - \ _` along edges, ramp fill elsewhere.
    case edges
    /// The character whose shape best fits each cell.
    case glyph

    /// The default characters of the ramp (and the edges style's fill), dark to bright.
    public static let defaultRamp = " .:-=+*#%@"

    var usesChars: Bool { self == .ramp || self == .edges || self == .glyph }

    /// Pixels per cell.
    func subpixels(cellAspect: Float) -> (sx: Int, sy: Int) {
        switch self {
        case .ramp: (1, 1)
        case .half: (1, 2)
        case .quadrant: (2, 2)
        case .sextant: (2, 3)
        case .octant, .braille: (2, 4)
        case .edges, .glyph: (4, min(max(Int((4 / cellAspect).rounded()), 4), 12))
        }
    }

    /// The dithering used when none in particular is asked for. Styles that
    /// reduce a cell to dots on and off need it to show any tone.
    func defaultDither(color: Bool) -> Dither {
        switch self {
        case .braille: .atkinson
        case .half, .quadrant, .sextant, .octant: color ? .none : .atkinson
        case .ramp, .edges, .glyph: .none
        }
    }

    func draw(_ field: Field, _ p: StyleParams) throws -> Canvas {
        switch self {
        case .ramp: drawRamp(field, p)
        case .half: drawBlocks(field, p, table: [0x20, 0x2580, 0x2584, 0x2588])
        case .quadrant: drawBlocks(field, p, table: MosaicTables.quadrants)
        case .sextant: drawBlocks(field, p, table: MosaicTables.sextants)
        case .octant: drawBlocks(field, p, table: MosaicTables.octants)
        case .braille: drawBraille(field, p)
        case .edges: drawEdges(field, p)
        case .glyph: try drawGlyphs(field, p)
        }
    }
}

/// The image at style resolution: each cell holds `sx × sy` pixels.
struct Field {
    let width: Int
    let height: Int
    let sx: Int
    let sy: Int
    let rgb: [Lin]
    let lab: [Lab]

    var columns: Int { width / sx }
    var rows: Int { height / sy }

    /// Indices into the pixel arrays of cell `i`, row-major.
    func cell(_ i: Int) -> [Int] {
        let left = i % columns * sx, top = i / columns * sy
        return (0..<sx * sy).map { (top + $0 / sx) * width + left + $0 % sx }
    }

    func meanRGB(_ indices: [Int]) -> Lin? {
        if indices.isEmpty { return nil }
        return indices.reduce(into: Lin.zero) { $0 += rgb[$1] } / Float(indices.count)
    }

    func meanLight(_ indices: [Int]) -> Float {
        indices.reduce(into: Float(0)) { $0 += lab[$1].x } / Float(indices.count)
    }

    func canvas(_ cell: (Int) -> Cell) -> Canvas {
        Canvas(columns: columns, rows: rows, cells: (0..<columns * rows).map(cell))
    }
}

/// What a style needs besides the field.
struct StyleParams {
    let color: Bool
    let target: ColorTarget
    let dither: Dither
    /// `nil` for the style's default.
    let chars: [Unicode.Scalar]?
    let edgeThreshold: Float
    /// What "no ink" is: transparency was flattened onto it.
    let background: Lin

    var ramp: [Unicode.Scalar] { chars ?? Array(Style.defaultRamp.unicodeScalars) }

    /// A single-colour style's cell, painted per `ColorTarget`.
    func painted(_ scalar: Unicode.Scalar, _ paint: Lin?) -> Cell {
        var cell = Cell(scalar)
        guard color, let paint else { return cell }
        if target != .bg { cell.fg = Color.rgb(Color.vivid(paint)) }
        if target == .bg { cell.bg = Color.rgb(paint) }
        if target == .both { cell.bg = Color.rgb(paint * 0.4) }
        return cell
    }
}

private func drawRamp(_ f: Field, _ p: StyleParams) -> Canvas {
    let chars = p.ramp
    let light = (0..<f.columns * f.rows).map { f.meanLight(f.cell($0)) }
    let levels = p.dither.levels(light, width: f.columns, height: f.rows, count: chars.count)
    return f.canvas { p.painted(chars[levels[$0]], f.meanRGB(f.cell($0))) }
}

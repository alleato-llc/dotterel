// Glyph matching: every candidate character is drawn into a cell once and
// scaled down to the field's grid; each cell takes the character that best
// matches it on two counts, both on lightness:
//
// - tone: the glyph's mean ink against the cell's mean lightness, with white
//   meeting the densest glyph;
// - shape: one minus the correlation of the glyph's ink pattern with the
//   cell's, weighted by how much structure the cell has.
//
// Colour is then fitted to the chosen glyph by least squares. The reasoning is
// in rust/crates/dotterel-core/src/style/glyph.rs, which this follows.
import Foundation

/// How much a perfect shape match is worth against tone.
private let shapeWeight: Float = 0.08
/// A cell whose lightness varies this much (standard deviation) counts as
/// fully structured.
private let structureScale: Float = 0.3

private struct Glyph {
    let scalar: Unicode.Scalar
    let coverage: [Float]
    let mean: Float
    /// `coverage − mean`, and its length.
    let centered: [Float]
    let norm: Float
    let sum: Float
    let sum2: Float

    init(_ scalar: Unicode.Scalar, coverage: [Float]) {
        self.scalar = scalar
        self.coverage = coverage
        sum = coverage.reduce(0, +)
        let mean = sum / Float(coverage.count)
        self.mean = mean
        centered = coverage.map { $0 - mean }
        norm = centered.reduce(0) { $0 + $1 * $1 }.squareRoot()
        sum2 = coverage.reduce(0) { $0 + $1 * $1 }
    }
}

func drawGlyphs(_ f: Field, _ p: StyleParams) throws -> Canvas {
    let chars = p.chars ?? (0x20...0x7E).map { Unicode.Scalar(UInt8($0)) }
    let glyphs = try chars.map { scalar in
        guard let shape = GlyphShapes.coverage(of: scalar) else {
            throw DotterelError.unknownGlyph(scalar)
        }
        return Glyph(scalar, coverage: resample(
            shape, zero: 0, from: (GlyphShapes.width, GlyphShapes.height), to: (f.sx, f.sy)
        ) { $0 += $1 * $2 })
    }
    let densest = max(glyphs.map(\.mean).max() ?? 0, 0.05)
    let toneWeight: Float = p.color && p.target != .fg ? 0.1 : 1
    return f.canvas { i in
        let px = f.cell(i)
        let glyph = choose(glyphs, px.map { f.lab[$0].x }, densest: densest, toneWeight: toneWeight)
        if !p.color { return Cell(glyph.scalar) }
        let colors = px.map { f.rgb[$0] }
        return p.target == .fg
            ? fitForeground(glyph, colors, background: p.background)
            : fitBoth(glyph, colors)
    }
}

private func choose(_ glyphs: [Glyph], _ t: [Float], densest: Float, toneWeight: Float) -> Glyph {
    let n = Float(t.count)
    let mean = t.reduce(0, +) / n
    let centered = t.map { $0 - mean }
    let norm = centered.reduce(0) { $0 + $1 * $1 }.squareRoot()
    let structure = min(norm / n.squareRoot() / structureScale, 1)
    var best: (score: Float, index: Int) = (.infinity, 0)
    for (index, g) in glyphs.enumerated() {
        let off = g.mean / densest - mean
        var correlation: Float = 0
        if g.norm > 1e-6, norm > 1e-6 {
            for k in centered.indices { correlation += g.centered[k] * centered[k] }
            correlation /= g.norm * norm
        }
        let score = toneWeight * (off * off) + shapeWeight * structure * (1 - correlation)
        // Ties keep the earlier character, so a flat dark cell stays a space.
        if score < best.score - 1e-6 { best = (score, index) }
    }
    return glyphs[best.index]
}

/// `pixel ≈ background + ink·(fg − background)`, then raised to full
/// brightness, since the ink already carries the tone.
private func fitForeground(_ g: Glyph, _ c: [Lin], background: Lin) -> Cell {
    if g.sum2 <= 1e-6 { return Cell(g.scalar) }
    var dot = Lin.zero
    for k in c.indices { dot += g.coverage[k] * (c[k] - background) }
    let fg = pointwiseMax(background + dot / g.sum2, .zero)
    return Cell(g.scalar, fg: Color.rgb(Color.vivid(fg)))
}

/// Least squares for `pixel ≈ bg + ink·(fg − bg)`.
private func fitBoth(_ g: Glyph, _ c: [Lin]) -> Cell {
    let n = Float(c.count)
    let denominator = n * g.sum2 - g.sum * g.sum
    var sum = Lin.zero, dot = Lin.zero
    for k in c.indices {
        sum += c[k]
        dot += g.coverage[k] * c[k]
    }
    let slope = denominator > 1e-6 ? (n * dot - g.sum * sum) / denominator : .zero
    let bg = ((sum - slope * g.sum) / n).clamped(lowerBound: .zero, upperBound: .one)
    let fg = (bg + slope).clamped(lowerBound: .zero, upperBound: .one)
    return Cell(g.scalar, fg: g.scalar == " " ? nil : Color.rgb(fg), bg: Color.rgb(bg))
}

/// What a character looks like in a cell. Letters come from the table the Rust
/// engine wrote; blocks and braille are exact shapes.
enum GlyphShapes {
    static let width = table.width
    static let height = table.height

    static func coverage(of scalar: Unicode.Scalar) -> [Float]? {
        if scalar == " " { return [Float](repeating: 0, count: width * height) }
        if let shape = table.shapes[scalar] { return shape }
        if let (rows, mask) = mosaics[scalar.value] { return mosaic(rows: rows, mask: mask) }
        if (0x2801...0x28FF).contains(scalar.value) { return braille(scalar.value - 0x2800) }
        return nil
    }

    private static let table: (width: Int, height: Int, shapes: [Unicode.Scalar: [Float]]) = {
        let bytes = [UInt8](Data(base64Encoded: GlyphTable.base64, options: .ignoreUnknownCharacters)!)
        let (width, height) = (Int(bytes[0]), Int(bytes[1]))
        var shapes: [Unicode.Scalar: [Float]] = [:]
        var at = 2
        for code in UInt8(ascii: "!")...UInt8(ascii: "~") {
            let box = bytes[at..<at + 4].map(Int.init)
            at += 4
            var shape = [Float](repeating: 0, count: width * height)
            for y in box[2]..<box[3] {
                for x in box[0]..<box[1] {
                    shape[y * width + x] = Float(bytes[at]) / 255
                    at += 1
                }
            }
            shapes[Unicode.Scalar(code)] = shape
        }
        return (width, height, shapes)
    }()

    private static let mosaics: [UInt32: (rows: Int, mask: Int)] = {
        var map: [UInt32: (rows: Int, mask: Int)] = [:]
        // Coarsest first, so a character in several tables keeps its simplest grid.
        for (rows, table) in [
            (2, MosaicTables.quadrants), (3, MosaicTables.sextants), (4, MosaicTables.octants),
        ] {
            for (mask, scalar) in table.enumerated() where scalar != 0x20 && map[scalar] == nil {
                map[scalar] = (rows, mask)
            }
        }
        return map
    }()

    private static func mosaic(rows: Int, mask: Int) -> [Float] {
        var out = [Float](repeating: 0, count: width * height)
        let split = Int((Float(width) / 2).rounded())
        for bit in 0..<rows * 2 where mask >> bit & 1 == 1 {
            let columns = bit % 2 == 0 ? 0..<split : split..<width
            let top = Int((Float(height) * Float(bit / 2) / Float(rows)).rounded())
            let bottom = Int((Float(height) * Float(bit / 2 + 1) / Float(rows)).rounded())
            for y in top..<bottom {
                for x in columns { out[y * width + x] = 1 }
            }
        }
        return out
    }

    private static func braille(_ mask: UInt32) -> [Float] {
        var out = [Float](repeating: 0, count: width * height)
        let dotWidth = Float(width) / 2, dotHeight = Float(height) / 4
        let radius = 0.32 * min(dotWidth, dotHeight)
        for (bit, dot) in brailleDots.enumerated() where mask >> bit & 1 == 1 {
            let cx = (Float(dot.0) + 0.5) * dotWidth, cy = (Float(dot.1) + 0.5) * dotHeight
            for y in 0..<height {
                for x in 0..<width {
                    // 4×4 supersampling for a smooth edge.
                    var hits: Float = 0
                    for s in 0..<16 {
                        let dx = Float(x) + (Float(s % 4) + 0.5) / 4 - cx
                        let dy = Float(y) + (Float(s / 4) + 0.5) / 4 - cy
                        if dx * dx + dy * dy <= radius * radius { hits += 1 }
                    }
                    out[y * width + x] = min(out[y * width + x] + hits / 16, 1)
                }
            }
        }
        return out
    }
}

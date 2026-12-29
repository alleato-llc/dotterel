// sRGB ↔ linear light ↔ Oklab, and quantizing a canvas to a palette. All
// arithmetic on colour happens in linear light (mixing, averaging) or Oklab
// (distance, lightness); never on sRGB bytes.
import Foundation

/// Linear-light RGB, each channel 0...1.
typealias Lin = SIMD3<Float>
/// Oklab: L 0...1, a and b roughly ±0.4.
typealias Lab = SIMD3<Float>

/// How many colours the output may use.
public enum ColorDepth: String, CaseIterable, Sendable {
    case none
    case ansi16 = "16"
    case ansi256 = "256"
    case truecolor

    /// The palette this depth quantizes to when none is named.
    var defaultPalette: Palette? {
        switch self {
        case .none, .truecolor: nil
        case .ansi16: .ansi16
        case .ansi256: .xterm256
        }
    }
}

/// Which part of a cell a single-colour style paints.
public enum ColorTarget: String, CaseIterable, Sendable {
    /// The character takes the colour (classic coloured ASCII).
    case fg
    /// The cell's background takes the colour.
    case bg
    /// Both: styles that can fit two colours per cell do (glyph, braille); the
    /// others paint the background a dimmed copy of the foreground.
    case both
}

enum Color {
    private static func srgbToLinear(_ c: Float) -> Float {
        c <= 0.04045 ? c / 12.92 : powf((c + 0.055) / 1.055, 2.4)
    }

    private static func linearToSRGB(_ value: Float) -> Float {
        let c = min(max(value, 0), 1)
        return c <= 0.003_130_8 ? c * 12.92 : 1.055 * powf(c, 1.0 / 2.4) - 0.055
    }

    /// sRGB byte → linear.
    static let byteToLinear: [Float] = (0..<256).map { srgbToLinear(Float($0) / 255) }

    static func linear(_ c: RGB) -> Lin {
        Lin(byteToLinear[Int(c.r)], byteToLinear[Int(c.g)], byteToLinear[Int(c.b)])
    }

    static func rgb(_ c: Lin) -> RGB {
        func byte(_ v: Float) -> UInt8 { UInt8((linearToSRGB(v) * 255).rounded()) }
        return RGB(byte(c.x), byte(c.y), byte(c.z))
    }

    /// Björn Ottosson's matrices.
    static func oklab(_ c: Lin) -> Lab {
        let (r, g, b) = (c.x, c.y, c.z)
        let l0: Float = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b
        let m0: Float = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b
        let s0: Float = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b
        let l = cbrtf(l0), m = cbrtf(m0), s = cbrtf(s0)
        let lightness: Float = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s
        let a: Float = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s
        let bb: Float = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s
        return Lab(lightness, a, bb)
    }

    static func linear(oklab c: Lab) -> Lin {
        let (ll, a, b) = (c.x, c.y, c.z)
        let l0: Float = ll + 0.396_337_78 * a + 0.215_803_76 * b
        let m0: Float = ll - 0.105_561_346 * a - 0.063_854_17 * b
        let s0: Float = ll - 0.089_484_18 * a - 1.291_485_5 * b
        let l = l0 * l0 * l0, m = m0 * m0 * m0, s = s0 * s0 * s0
        let r: Float = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s
        let g: Float = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s
        let bb: Float = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s
        return Lin(r, g, bb).clamped(lowerBound: .zero, upperBound: .one)
    }

    /// `c` at full brightness, same hue and saturation. When the character
    /// already says how bright a cell is (its ink), colouring it with the
    /// cell's mean darkens it twice; the ink's colour should carry only the hue.
    static func vivid(_ c: Lin) -> Lin {
        let top = c.max()
        return top < 1e-4 ? .one : c / top
    }

    /// The canvas's colours, snapped to `palette`, spreading the error to
    /// neighbouring cells when `dither` diffuses. Foregrounds and backgrounds
    /// are two separate fields.
    static func quantize(_ canvas: inout Canvas, to palette: Palette, dither: Dither) {
        for path in [\Cell.fg, \Cell.bg] {
            var field = canvas.cells.map { $0[keyPath: path].map(linear) }
            dither.diffuse(&field, width: canvas.columns, height: canvas.rows) {
                linear(palette.colors[palette.nearestIndex(oklab($0))])
            }
            for i in field.indices {
                canvas.cells[i][keyPath: path] = field[i].map { palette.nearest(rgb($0)) }
            }
        }
    }
}

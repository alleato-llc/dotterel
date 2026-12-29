import Foundation

/// Tone and colour adjustments, applied in Oklab so "brighter" and "more
/// contrast" mean what the eye expects and hue is left alone.
public struct Adjust: Equatable, Sendable {
    /// Added to lightness: -1...1, 0 is unchanged.
    public var brightness: Float = 0
    /// Lightness spread around mid-gray: 0...4, 1 is unchanged.
    public var contrast: Float = 1
    /// Lightness gamma: 0.1...10, 1 is unchanged; above 1 lifts shadows.
    public var gamma: Float = 1
    /// Chroma scale: 0...4, 1 is unchanged, 0 is grayscale.
    public var saturation: Float = 1
    /// Flip lightness (keeping hue): for dark-on-light viewers.
    public var invert = false

    public init() {}

    func validate() throws {
        try inRange("brightness", "between -1 and 1", -1...1, brightness)
        try inRange("contrast", "between 0 and 4", 0...4, contrast)
        try inRange("gamma", "between 0.1 and 10", 0.1...10, gamma)
        try inRange("saturation", "between 0 and 4", 0...4, saturation)
    }

    /// The adjusted colours and their Oklab values (lightness is what the
    /// styles threshold on).
    func prepare(_ pixels: [Lin]) -> (rgb: [Lin], lab: [Lab]) {
        if self == Adjust() { return (pixels, pixels.map(Color.oklab)) }
        let lab = pixels.map(apply)
        return (lab.map { Color.linear(oklab: $0) }, lab)
    }

    private func apply(_ c: Lin) -> Lab {
        func unit(_ v: Float) -> Float { min(max(v, 0), 1) }
        let lab = Color.oklab(c)
        var l = unit(lab.x + brightness)
        l = unit((l - 0.5) * contrast + 0.5)
        if gamma != 1 { l = powf(l, 1 / gamma) }
        if invert { l = 1 - l }
        return Lab(l, lab.y * saturation, lab.z * saturation)
    }
}

func inRange(_ name: String, _ range: String, _ bounds: ClosedRange<Float>, _ value: Float) throws {
    guard bounds.contains(value) else {
        throw DotterelError.outOfRange(name: name, range: range, value: value)
    }
}

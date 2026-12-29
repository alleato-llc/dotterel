/// Dithering: spread the error of snapping a value to a few levels (ramp
/// characters, dots on or off, palette colours) so tones survive.
public enum Dither: String, CaseIterable, Sendable {
    case none
    case floydSteinberg = "floyd-steinberg"
    case atkinson
    case bayer4
    case bayer8

    /// `(dx, dy, weight)` for the error-diffusion kinds.
    private var kernel: [(dx: Int, dy: Int, weight: Float)] {
        switch self {
        case .floydSteinberg:
            [(1, 0, 7.0 / 16), (-1, 1, 3.0 / 16), (0, 1, 5.0 / 16), (1, 1, 1.0 / 16)]
        // Atkinson diffuses only 6/8 of the error: lighter, crisper.
        case .atkinson:
            [(1, 0, 0.125), (2, 0, 0.125), (-1, 1, 0.125), (0, 1, 0.125), (1, 1, 0.125), (0, 2, 0.125)]
        case .none, .bayer4, .bayer8:
            []
        }
    }

    /// Threshold offset in -0.5..<0.5 at (x, y) for the ordered kinds.
    private func ordered(_ x: Int, _ y: Int) -> Float? {
        let n: Int
        switch self {
        case .bayer4: n = 4
        case .bayer8: n = 8
        default: return nil
        }
        return (Float(Self.bayer(x % n, y % n, n)) + 0.5) / Float(n * n) - 0.5
    }

    /// The Bayer matrix entry, built recursively from the 2×2 one.
    private static func bayer(_ x: Int, _ y: Int, _ n: Int) -> Int {
        if n == 1 { return 0 }
        let half = n / 2
        let quadrant = [0, 2, 3, 1][(y / half) * 2 + x / half]
        return 4 * bayer(x % half, y % half, half) + quadrant
    }

    /// Snaps each value (0...1, row-major) to one of `count` evenly spaced
    /// levels and returns the level indices.
    func levels(_ values: [Float], width: Int, height: Int, count: Int) -> [Int] {
        let top = Float(max(count, 1) - 1)
        if top == 0 { return [Int](repeating: 0, count: values.count) }
        func snap(_ v: Float) -> Int { Int((min(max(v, 0), 1) * top).rounded()) }
        if ordered(0, 0) != nil {
            return values.enumerated().map { i, v in
                snap(v + (ordered(i % width, i / width) ?? 0) / top)
            }
        }
        let kernel = self.kernel
        var work = values
        var out = [Int](repeating: 0, count: values.count)
        for y in 0..<height {
            for x in 0..<width {
                let i = y * width + x
                let level = snap(work[i])
                out[i] = level
                let error = work[i] - Float(level) / top
                for k in kernel {
                    let nx = x + k.dx, ny = y + k.dy
                    if nx >= 0, nx < width, ny < height {
                        work[ny * width + nx] += error * k.weight
                    }
                }
            }
        }
        return out
    }

    /// Snaps each present colour with `snap`, diffusing the error to present
    /// neighbours (or offsetting by the ordered matrix).
    func diffuse(_ field: inout [Lin?], width: Int, height: Int, snap: (Lin) -> Lin) {
        let kernel = self.kernel
        for y in 0..<height {
            for x in 0..<width {
                let i = y * width + x
                guard let c = field[i] else { continue }
                var target = c
                if let offset = ordered(x, y) {
                    // A fixed spread: about one step of the 256-colour cube.
                    target = (c + offset * 0.15).clamped(lowerBound: .zero, upperBound: .one)
                }
                let snapped = snap(target)
                field[i] = snapped
                let error = c - snapped
                for k in kernel {
                    let nx = x + k.dx, ny = y + k.dy
                    if nx >= 0, nx < width, ny < height, let n = field[ny * width + nx] {
                        field[ny * width + nx] = (n + error * k.weight)
                            .clamped(lowerBound: .zero, upperBound: .one)
                    }
                }
            }
        }
    }
}

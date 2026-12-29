// A decoded image in linear light with premultiplied alpha, and the one
// resampler everything goes through.

struct Raster: Sendable {
    let width: Int
    let height: Int
    /// Linear RGB with premultiplied alpha.
    let pixels: [SIMD4<Float>]

    /// Area-averaged resize: each output pixel is the mean of the source area it
    /// covers (fractional pixels weighted), which is exact for the downscaling
    /// this is mostly used for and a smooth box filter when enlarging.
    func resampled(width newWidth: Int, height newHeight: Int) -> Raster {
        Raster(
            width: newWidth, height: newHeight,
            pixels: resample(pixels, zero: .zero, from: (width, height), to: (newWidth, newHeight)) {
                $0 += $1 * $2
            })
    }

    /// The image composited over `background` (linear), dropping alpha.
    func flattened(over background: Lin) -> [Lin] {
        pixels.map { p in
            Lin(p.x, p.y, p.z) + background * (1 - p.w)
        }
    }
}

/// Separable area averaging: rows first, then columns.
func resample<Pixel>(
    _ values: [Pixel], zero: Pixel, from: (width: Int, height: Int), to: (width: Int, height: Int),
    add: (inout Pixel, Pixel, Float) -> Void
) -> [Pixel] {
    let horizontal = taps(from: from.width, to: to.width)
    let vertical = taps(from: from.height, to: to.height)
    var middle = [Pixel](repeating: zero, count: to.width * from.height)
    var out = [Pixel](repeating: zero, count: to.width * to.height)
    values.withUnsafeBufferPointer { values in
        for y in 0..<from.height {
            for x in 0..<to.width {
                var sum = zero
                for tap in horizontal[x] { add(&sum, values[y * from.width + tap.index], tap.weight) }
                middle[y * to.width + x] = sum
            }
        }
    }
    middle.withUnsafeBufferPointer { middle in
        for y in 0..<to.height {
            for x in 0..<to.width {
                var sum = zero
                for tap in vertical[y] { add(&sum, middle[tap.index * to.width + x], tap.weight) }
                out[y * to.width + x] = sum
            }
        }
    }
    return out
}

/// For each of `to` output positions, the source indices it covers and their
/// weights (summing to 1).
private func taps(from: Int, to: Int) -> [[(index: Int, weight: Float)]] {
    let scale = Double(from) / Double(to)
    return (0..<to).map { i in
        let start = Double(i) * scale, end = Double(i + 1) * scale
        var taps: [(index: Int, weight: Float)] = []
        var j = Int(start.rounded(.down))
        while Double(j) < end, j < from {
            let covered = max(min(end, Double(j) + 1) - max(start, Double(j)), 0)
            if covered > 0 { taps.append((j, Float(covered / scale))) }
            j += 1
        }
        return taps
    }
}

import Foundation

/// A decoded image, ready to render as many times as needed.
public struct Picture: Sendable {
    /// The largest side an input image may have.
    public static let maxSide = 16_384

    let raster: Raster

    public var width: Int { raster.width }
    public var height: Int { raster.height }

    /// From 8-bit sRGB pixels, row by row: red, green, blue, alpha (not premultiplied).
    public init(width: Int, height: Int, rgba: [UInt8]) throws {
        guard width > 0, height > 0 else { throw DotterelError.emptyImage }
        guard width <= Self.maxSide, height <= Self.maxSide else {
            throw DotterelError.imageTooLarge(width: width, height: height, limit: Self.maxSide)
        }
        precondition(rgba.count == width * height * 4, "rgba must be 4 bytes per pixel")
        let linear = Color.byteToLinear
        let pixels = [SIMD4<Float>](unsafeUninitializedCapacity: width * height) { out, count in
            rgba.withUnsafeBufferPointer { bytes in
                for i in 0..<width * height {
                    let a = Float(bytes[i * 4 + 3]) / 255
                    out.initializeElement(at: i, to: SIMD4(
                        linear[Int(bytes[i * 4])] * a,
                        linear[Int(bytes[i * 4 + 1])] * a,
                        linear[Int(bytes[i * 4 + 2])] * a,
                        a))
                }
            }
            count = width * height
        }
        raster = Raster(width: width, height: height, pixels: pixels)
    }

    init(raster: Raster) {
        self.raster = raster
    }

    /// A copy no larger than `maxSide` on its long side (area-averaged), for
    /// previews that render many times.
    public func shrunk(to maxSide: Int) -> Picture {
        let long = max(width, height)
        if long <= maxSide { return self }
        let scale = Double(maxSide) / Double(long)
        return Picture(raster: raster.resampled(
            width: max(Int((Double(width) * scale).rounded()), 1),
            height: max(Int((Double(height) * scale).rounded()), 1)))
    }

    /// The picture's average colour, over black.
    public var averageColor: RGB {
        let one = raster.resampled(width: 1, height: 1)
        return Color.rgb(one.flattened(over: .zero)[0])
    }
}

extension UnsafeMutableBufferPointer {
    fileprivate func initializeElement(at index: Int, to value: Element) {
        (baseAddress! + index).initialize(to: value)
    }
}

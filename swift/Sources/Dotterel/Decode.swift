// Decoding, through the system's codecs. The input is untrusted: its type and
// dimensions are checked before any pixels are decoded.
#if canImport(ImageIO)
import CoreGraphics
import Foundation
import ImageIO

extension Picture {
    /// The formats the Rust engine reads, so both refuse the same files.
    private static let types: Set<String> = [
        "public.png", "public.jpeg", "com.compuserve.gif", "org.webmproject.webp",
        "com.microsoft.bmp", "public.tiff",
    ]

    /// Decodes PNG, JPEG, GIF (first frame), WebP, BMP or TIFF bytes, applying
    /// the EXIF orientation.
    public static func decode(_ data: Data) throws -> Picture {
        guard let source = CGImageSourceCreateWithData(data as CFData, nil),
              let type = CGImageSourceGetType(source) as String?, types.contains(type) else {
            throw DotterelError.decode("the format is not PNG, JPEG, GIF, WebP, BMP or TIFF")
        }
        let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any] ?? [:]
        let width = properties[kCGImagePropertyPixelWidth] as? Int ?? 0
        let height = properties[kCGImagePropertyPixelHeight] as? Int ?? 0
        guard width <= maxSide, height <= maxSide else {
            throw DotterelError.imageTooLarge(width: width, height: height, limit: maxSide)
        }
        guard width > 0, height > 0, let image = CGImageSourceCreateImageAtIndex(source, 0, nil) else {
            throw DotterelError.decode("its data is damaged or incomplete")
        }
        let bytes = try rgba(image)
        let orientation = properties[kCGImagePropertyOrientation] as? Int ?? 1
        let upright = oriented(bytes, width: image.width, height: image.height, orientation)
        return try Picture(width: upright.width, height: upright.height, rgba: upright.bytes)
    }

    /// The image's own 8-bit values. Colour profiles are ignored, as the Rust
    /// engine does: a pixel is taken to be sRGB.
    private static func rgba(_ image: CGImage) throws -> [UInt8] {
        let (width, height) = (image.width, image.height)
        let order = image.bitmapInfo.intersection(.byteOrderMask)
        let model = image.colorSpace?.model
        let channels = image.bitsPerPixel / 8
        let plain = image.bitsPerComponent == 8 && !image.bitmapInfo.contains(.floatComponents)
            && (order == [] || order == .byteOrder32Big || channels == 1)
        let layout: (r: Int, g: Int, b: Int, a: Int?)? = switch (model, channels, image.alphaInfo) {
        case (.rgb, 3, .none), (.rgb, 4, .noneSkipLast): (0, 1, 2, nil)
        case (.rgb, 4, .last): (0, 1, 2, 3)
        case (.monochrome, 1, .none): (0, 0, 0, nil)
        default: nil
        }
        // Read as stored when possible: drawing would premultiply, which loses
        // colour in transparent pixels.
        if plain, let layout, let data = image.dataProvider?.data as Data?,
           data.count >= (height - 1) * image.bytesPerRow + width * channels {
            var out = [UInt8](repeating: 255, count: width * height * 4)
            data.withUnsafeBytes { (source: UnsafeRawBufferPointer) in
                for y in 0..<height {
                    for x in 0..<width {
                        let from = y * image.bytesPerRow + x * channels
                        let to = (y * width + x) * 4
                        out[to] = source[from + layout.r]
                        out[to + 1] = source[from + layout.g]
                        out[to + 2] = source[from + layout.b]
                        if let a = layout.a { out[to + 3] = source[from + a] }
                    }
                }
            }
            return out
        }
        return try drawn(image)
    }

    /// The other layouts (palettes, 16 bits, CMYK…), drawn by the system.
    private static func drawn(_ image: CGImage) throws -> [UInt8] {
        let (width, height) = (image.width, image.height)
        var out = [UInt8](repeating: 0, count: width * height * 4)
        // An RGB image is drawn in its own space, so nothing is converted.
        let base = image.colorSpace?.baseColorSpace ?? image.colorSpace
        let space = base.flatMap { $0.model == .rgb && $0.supportsOutput ? $0 : nil }
            ?? CGColorSpace(name: CGColorSpace.sRGB)!
        let ok = out.withUnsafeMutableBytes { buffer -> Bool in
            guard let context = CGContext(
                data: buffer.baseAddress, width: width, height: height, bitsPerComponent: 8,
                bytesPerRow: width * 4, space: space,
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return false }
            context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
            return true
        }
        guard ok else { throw DotterelError.decode("its pixel format is not supported") }
        for i in 0..<width * height {
            let a = Int(out[i * 4 + 3])
            if a == 0 || a == 255 { continue }
            for k in 0..<3 {
                out[i * 4 + k] = UInt8(min((Int(out[i * 4 + k]) * 255 + a / 2) / a, 255))
            }
        }
        return out
    }

    /// Pixels turned and flipped as an EXIF orientation (1...8) asks.
    private static func oriented(
        _ bytes: [UInt8], width: Int, height: Int, _ orientation: Int
    ) -> (width: Int, height: Int, bytes: [UInt8]) {
        guard (2...8).contains(orientation) else { return (width, height, bytes) }
        let turned = orientation >= 5
        let (w, h) = turned ? (height, width) : (width, height)
        var out = [UInt8](repeating: 0, count: bytes.count)
        for y in 0..<h {
            for x in 0..<w {
                let (sx, sy) = switch orientation {
                case 2: (width - 1 - x, y)
                case 3: (width - 1 - x, height - 1 - y)
                case 4: (x, height - 1 - y)
                case 5: (y, x)
                case 6: (y, height - 1 - x)
                case 7: (width - 1 - y, height - 1 - x)
                default: (width - 1 - y, x)
                }
                for k in 0..<4 {
                    out[(y * w + x) * 4 + k] = bytes[(sy * width + sx) * 4 + k]
                }
            }
        }
        return (w, h, out)
    }
}
#endif

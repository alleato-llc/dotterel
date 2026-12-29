// Line art: where a cell holds an edge, a character drawn along it; elsewhere
// the ramp. Edges are Sobel gradients on lightness at sub-cell resolution; a
// cell's direction is the magnitude-weighted mean of its pixels' (in
// doubled-angle form, so opposite gradients agree on the same line).
import Foundation

func drawEdges(_ f: Field, _ p: StyleParams) -> Canvas {
    let chars = p.ramp
    let (w, h) = (f.width, f.height)
    func l(_ x: Int, _ y: Int) -> Float {
        f.lab[min(max(y, 0), h - 1) * w + min(max(x, 0), w - 1)].x
    }
    // Gradient per pixel; divided by 4 so a magnitude is a lightness step.
    var gradient = [SIMD2<Float>](repeating: .zero, count: w * h)
    for y in 0..<h {
        for x in 0..<w {
            var gx = l(x + 1, y - 1) + 2 * l(x + 1, y)
            gx = gx + l(x + 1, y + 1) - l(x - 1, y - 1)
            gx = gx - 2 * l(x - 1, y) - l(x - 1, y + 1)
            var gy = l(x - 1, y + 1) + 2 * l(x, y + 1)
            gy = gy + l(x + 1, y + 1) - l(x - 1, y - 1)
            gy = gy - 2 * l(x, y - 1) - l(x + 1, y - 1)
            gradient[y * w + x] = SIMD2(gx / 4, gy / 4)
        }
    }
    let light = (0..<f.columns * f.rows).map { f.meanLight(f.cell($0)) }
    let fill = p.dither.levels(light, width: f.columns, height: f.rows, count: chars.count)
    let n = f.sx * f.sy
    return f.canvas { i in
        let px = f.cell(i)
        var c2: Float = 0, s2: Float = 0
        var count = 0, rowSum = 0
        for (k, index) in px.enumerated() {
            let g = gradient[index]
            let magnitude = (g.x * g.x + g.y * g.y).squareRoot()
            if magnitude > p.edgeThreshold {
                let theta = atan2f(g.y, g.x)
                c2 += magnitude * cosf(2 * theta)
                s2 += magnitude * sinf(2 * theta)
                count += 1
                rowSum += k / f.sx
            }
        }
        let paint = f.meanRGB(px)
        // An edge must cross a good part of the cell, not graze a corner.
        if count * 8 < n || (c2 == 0 && s2 == 0) {
            return p.painted(chars[fill[i]], paint)
        }
        // Edge direction = gradient direction + 90°, in 0..<180 with y down.
        let theta = atan2f(s2, c2) / 2
        var phi = (theta * 57.295_78 + 90).truncatingRemainder(dividingBy: 180)
        if phi < 0 { phi += 180 }
        let low = Float(rowSum) / Float(count) >= Float(f.sy) * 2 / 3
        let scalar: Unicode.Scalar = switch phi {
        case 22.5..<67.5: "\\"
        case 67.5..<112.5: "|"
        case 112.5..<157.5: "/"
        default: low ? "_" : "-"
        }
        return p.painted(scalar, paint)
    }
}

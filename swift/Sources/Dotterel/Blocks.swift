// Half blocks, the 2×N mosaics, and braille.
//
// With colour, a mosaic cell's pixels are split into the two groups that best
// explain them (every partition is tried: at most 128 for an octant), the split
// is the character and the group means are its two colours. Without colour,
// pixels are dithered on or off and the pattern is the character.

func drawBlocks(_ f: Field, _ p: StyleParams, table: [UInt32]) -> Canvas {
    func scalar(_ mask: Int) -> Unicode.Scalar { Unicode.Scalar(table[mask])! }
    if !p.color {
        let on = p.dither.levels(f.lab.map(\.x), width: f.width, height: f.height, count: 2)
        return f.canvas { i in
            var mask = 0
            for (bit, px) in f.cell(i).enumerated() { mask |= on[px] << bit }
            return Cell(scalar(mask))
        }
    }
    return f.canvas { i in
        let px = f.cell(i)
        let mask = bestSplit(px.map { f.lab[$0] })
        func group(_ set: Int) -> RGB? {
            f.meanRGB(px.enumerated().filter { mask >> $0.offset & 1 == set }.map(\.element))
                .map(Color.rgb)
        }
        return Cell(scalar(mask), fg: mask == 0 ? nil : group(1), bg: group(0))
    }
}

/// The mask (bit i = pixel i in the "foreground" group) of the two-group split
/// with the least squared Oklab error; 0 when splitting does not help.
private func bestSplit(_ lab: [Lab]) -> Int {
    func norm2(_ s: Lab) -> Float { s.x * s.x + s.y * s.y + s.z * s.z }
    let n = lab.count
    let total = lab.reduce(Lab.zero, +)
    // Minimizing the within-group error is maximizing Σ|group sum|²/size.
    var best = norm2(total) / Float(n)
    var bestMask = 0
    // The last pixel is always in group 0, so each split is tried once.
    for mask in 1..<(1 << (n - 1)) {
        var s1 = Lab.zero
        for bit in 0..<n where mask >> bit & 1 == 1 { s1 += lab[bit] }
        let n1 = mask.nonzeroBitCount
        let score = norm2(s1) / Float(n1) + norm2(total - s1) / Float(n - n1)
        // A split must explain visibly more than one colour does.
        if score > best + 1e-4 {
            best = score
            bestMask = mask
        }
    }
    return bestMask
}

/// Braille dot bit → (column, row) on the 2×4 grid.
let brailleDots = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)]

func drawBraille(_ f: Field, _ p: StyleParams) -> Canvas {
    let on = p.dither.levels(f.lab.map(\.x), width: f.width, height: f.height, count: 2)
    return f.canvas { i in
        let px = f.cell(i)
        var mask: UInt32 = 0
        for (bit, dot) in brailleDots.enumerated() where on[px[dot.1 * 2 + dot.0]] == 1 {
            mask |= 1 << bit
        }
        let scalar: Unicode.Scalar = mask == 0 ? " " : Unicode.Scalar(0x2800 + mask)!
        let lit = f.meanRGB(px.filter { on[$0] == 1 })
        switch p.target {
        case .both where p.color:
            var cell = p.painted(scalar, lit)
            cell.bg = f.meanRGB(px.filter { on[$0] != 1 }).map(Color.rgb)
            return cell
        case .bg:
            return p.painted(scalar, f.meanRGB(px))
        default:
            return p.painted(scalar, lit ?? f.meanRGB(px))
        }
    }
}

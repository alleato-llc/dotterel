extension Canvas {
    /// The characters only, each row ending in a newline. Trailing spaces are
    /// kept so every line has the canvas's width.
    public var text: String {
        var out = String.UnicodeScalarView()
        for y in 0..<rows {
            out.append(contentsOf: row(y).lazy.map(\.scalar))
            out.append("\n")
        }
        return String(out)
    }

    /// Text with SGR escapes, written only when a colour changes, and a reset
    /// at the end of every line that used one, so nothing bleeds into the prompt.
    public func ansi(_ depth: ColorDepth = .truecolor) -> String {
        var codes = Codes(depth: depth)
        var out = String.UnicodeScalarView()
        for y in 0..<rows {
            var fg: RGB?
            var bg: RGB?
            for cell in row(y) {
                // A space shows no foreground: keep whatever is set.
                let wanted = cell.scalar == " " ? fg : cell.fg
                if wanted != fg || cell.bg != bg {
                    var sgr: [String] = []
                    if (fg != nil && wanted == nil) || (bg != nil && cell.bg == nil) {
                        sgr.append("0")
                        fg = nil
                        bg = nil
                    }
                    if wanted != fg, let wanted { sgr.append(codes.code(wanted, background: false)) }
                    if cell.bg != bg, let new = cell.bg { sgr.append(codes.code(new, background: true)) }
                    if !sgr.isEmpty {
                        out.append(contentsOf: "\u{1b}[\(sgr.joined(separator: ";"))m".unicodeScalars)
                    }
                    fg = wanted
                    bg = cell.bg
                }
                out.append(cell.scalar)
            }
            if fg != nil || bg != nil { out.append(contentsOf: "\u{1b}[0m".unicodeScalars) }
            out.append("\n")
        }
        return String(out)
    }
}

private struct Codes {
    let depth: ColorDepth
    private var cache: [RGB: Int] = [:]

    init(depth: ColorDepth) {
        self.depth = depth
    }

    mutating func code(_ c: RGB, background: Bool) -> String {
        switch depth {
        case .truecolor, .none:
            return "\(background ? 48 : 38);2;\(c.r);\(c.g);\(c.b)"
        case .ansi256:
            return "\(background ? 48 : 38);5;\(16 + index(c, in: .xterm256))"
        case .ansi16:
            let i = index(c, in: .ansi16)
            return String((i < 8 ? 30 + i : 82 + i) + (background ? 10 : 0))
        }
    }

    private mutating func index(_ c: RGB, in palette: Palette) -> Int {
        if let known = cache[c] { return known }
        let index = palette.nearestIndex(Color.oklab(Color.linear(c)))
        cache[c] = index
        return index
    }
}

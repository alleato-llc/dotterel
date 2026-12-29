/// A named palette. Adding one adds no code.
public struct Palette: Sendable, Equatable {
    public let name: String
    public let description: String
    public let colors: [RGB]
    private let lab: [Lab]

    private init(_ name: String, _ description: String, _ colors: [RGB]) {
        self.name = name
        self.description = description
        self.colors = colors
        self.lab = colors.map { Color.oklab(Color.linear($0)) }
    }

    private init(_ name: String, _ description: String, hexes: String) {
        self.init(name, description, hexes.split(separator: " ").map { RGB(hex: String($0))! })
    }

    /// The index of the closest colour in Oklab.
    func nearestIndex(_ c: Lab) -> Int {
        var best: (distance: Float, index: Int) = (.infinity, 0)
        for (i, p) in lab.enumerated() {
            let d = p - c
            let distance = d.x * d.x + d.y * d.y + d.z * d.z
            if distance < best.distance { best = (distance, i) }
        }
        return best.index
    }

    public func nearest(_ c: RGB) -> RGB {
        colors[nearestIndex(Color.oklab(Color.linear(c)))]
    }

    /// Every built-in palette.
    public static let all: [Palette] = [ansi16, xterm256, grayscale, gameboy, cga, pico8]

    public static func named(_ name: String) -> Palette? {
        all.first { $0.name == name.lowercased() }
    }

    /// xterm's default 16 colours. Real terminals substitute their theme's, so
    /// what a viewer sees varies; this is what dotterel aims for.
    public static let ansi16 = Palette(
        "ansi16", "the 16 terminal colours (xterm defaults; your theme may differ)",
        hexes: """
            000000 cd0000 00cd00 cdcd00 0000ee cd00cd 00cdcd e5e5e5 \
            7f7f7f ff0000 00ff00 ffff00 5c5cff ff00ff 00ffff ffffff
            """)

    private static let grays = (0..<24).map { i in
        let v = UInt8(8 + 10 * i)
        return RGB(v, v, v)
    }

    /// The xterm 256-colour palette *without* its first 16 entries: those are
    /// the theme-dependent ANSI colours. Index i here is terminal colour 16 + i.
    public static let xterm256: Palette = {
        let levels: [UInt8] = [0, 95, 135, 175, 215, 255]
        let cube = levels.flatMap { r in levels.flatMap { g in levels.map { b in RGB(r, g, b) } } }
        return Palette("xterm256", "the xterm 6×6×6 colour cube and 24 grays", cube + grays)
    }()

    public static let grayscale = Palette(
        "grayscale", "black, white and the 24 xterm grays",
        [RGB(0, 0, 0)] + grays + [RGB(255, 255, 255)])

    public static let gameboy = Palette(
        "gameboy", "the original Game Boy's four greens", hexes: "0f380f 306230 8bac0f 9bbc0f")

    public static let cga = Palette(
        "cga", "CGA palette 1, high intensity: black, cyan, magenta, white",
        hexes: "000000 55ffff ff55ff ffffff")

    public static let pico8 = Palette(
        "pico8", "the PICO-8 fantasy console's sixteen colours",
        hexes: """
            000000 1d2b53 7e2553 008751 ab5236 5f574f c2c3c7 fff1e8 \
            ff004d ffa300 ffec27 00e436 29adff 83769c ff77a8 ffccaa
            """)

    public static func == (a: Palette, b: Palette) -> Bool { a.name == b.name }
}

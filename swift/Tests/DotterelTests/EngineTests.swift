import Foundation
import Testing
@testable import Dotterel

private func flat(_ width: Int, _ height: Int, _ c: RGB, alpha: UInt8 = 255) throws -> Picture {
    try Picture(
        width: width, height: height,
        rgba: (0..<width * height).flatMap { _ in [c.r, c.g, c.b, alpha] })
}

@Suite struct GridTests {
    @Test func widthKeepsTheShapeWithTallCells() throws {
        let grid = try Grid.resolve(width: 200, height: 100, size: .width(40), cellAspect: 0.5)
        #expect(grid == (40, 10))
    }

    @Test(arguments: [(400, 100), (100, 400), (100, 100), (1, 5000), (5000, 1)])
    func fitStaysInsideTheBox(_ image: (Int, Int)) throws {
        let grid = try Grid.resolve(
            width: image.0, height: image.1, size: .fit(columns: 30, rows: 12), cellAspect: 0.5)
        #expect((1...30).contains(grid.columns) && (1...12).contains(grid.rows))
        #expect(grid.columns == 30 || grid.rows == 12)
    }

    @Test func zeroAndHugeAreRefused() throws {
        let picture = try flat(1, 16_000, RGB(0, 0, 0))
        #expect(throws: DotterelError.zeroSize("width")) {
            try picture.render(RenderOptions(size: .width(0)))
        }
        #expect(throws: DotterelError.zeroSize("height")) {
            try picture.render(RenderOptions(size: .exact(columns: 1, rows: 0)))
        }
        #expect(throws: DotterelError.gridTooLarge(columns: 2000, rows: 16_000_000)) {
            try picture.render(RenderOptions(size: .width(2000)))
        }
    }
}

@Suite struct DecodeTests {
    @Test func garbageIsAnError() {
        for bytes in [Data(), Data("not a picture".utf8), Data(repeating: 0xFF, count: 400)] {
            #expect(throws: DotterelError.self) { try Picture.decode(bytes) }
        }
    }

    @Test func aDamagedPictureNeverCrashes() throws {
        let good = try Data(contentsOf: URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().appending(path: "../../../fixtures/images/fade.png"))
        for i in stride(from: 0, to: good.count, by: 7) {
            var bad = good
            bad[i] ^= 0x5A
            _ = try? Picture.decode(bad)
            _ = try? Picture.decode(good.prefix(i))
        }
    }

    @Test func transparencyIsDrawnOverTheBackground() throws {
        var o = RenderOptions(style: .half, size: .exact(columns: 1, rows: 1))
        let clear = try flat(4, 4, RGB(255, 0, 0), alpha: 0)
        #expect(try clear.render(o)[0, 0].bg == RGB(0, 0, 0))
        o.background = RGB(0, 0, 255)
        #expect(try clear.render(o)[0, 0].bg == RGB(0, 0, 255))
    }
}

@Suite struct RenderTests {
    @Test(arguments: Style.allCases, ColorDepth.allCases)
    func everyStyleFillsTheGridItWasAskedFor(_ style: Style, _ color: ColorDepth) throws {
        let canvas = try fixture("bars.png").render(RenderOptions(style: style, size: .width(24), color: color))
        #expect(canvas.columns == 24 && canvas.rows == 6)
        #expect(canvas.cells.contains { $0.fg != nil || $0.bg != nil } == (color != .none))
    }

    @Test func charactersAreChecked() throws {
        let picture = try flat(4, 4, RGB(9, 9, 9))
        func draw(_ style: Style, _ chars: String) throws -> Canvas {
            var o = RenderOptions(style: style, size: .width(4))
            o.chars = chars
            return try picture.render(o)
        }
        for bad in ["", "a", "a\u{1b}", "a漢", "a🙂", "ae\u{301}"] {
            #expect(throws: DotterelError.self, "\(bad.debugDescription)") { try draw(.ramp, bad) }
        }
        #expect(throws: DotterelError.unknownGlyph("é")) { try draw(.glyph, "é") }
        // The block styles have no use for them, so they are not looked at.
        #expect(throws: Never.self) { try draw(.half, "") }
    }

    @Test func optionsOutOfRangeAreRefused() throws {
        var o = RenderOptions()
        o.adjust.contrast = .nan
        #expect(throws: DotterelError.self) { try flat(2, 2, RGB(0, 0, 0)).render(o) }
        o = RenderOptions()
        o.cellAspect = 0
        #expect(throws: DotterelError.self) { try flat(2, 2, RGB(0, 0, 0)).render(o) }
    }

    @Test func averageColorIsOneFlatColor() throws {
        #expect(try flat(5, 3, RGB(200, 40, 90)).averageColor == RGB(200, 40, 90))
    }

    @Test func shrinkingKeepsTheShape() throws {
        let small = try flat(400, 100, RGB(1, 2, 3)).shrunk(to: 40)
        #expect(small.width == 40 && small.height == 10)
    }
}

/// Every mask's character, drawn and read back.
@Test func mosaicTablesDrawAsThemselves() {
    for (rows, table) in [(2, MosaicTables.quadrants), (3, MosaicTables.sextants), (4, MosaicTables.octants)] {
        #expect(Set(table).count == table.count)
        for (mask, scalar) in table.enumerated() {
            let shape = GlyphShapes.coverage(of: Unicode.Scalar(scalar)!)!
            var read = 0
            for bit in 0..<rows * 2 {
                let x = (bit % 2 * 2 + 1) * GlyphShapes.width / 4
                let y = (bit / 2 * 2 + 1) * GlyphShapes.height / (rows * 2)
                if shape[y * GlyphShapes.width + x] == 1 { read |= 1 << bit }
            }
            #expect(read == mask, "\(String(scalar, radix: 16))")
        }
    }
}

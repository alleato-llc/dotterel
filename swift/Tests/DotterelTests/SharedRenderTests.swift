import Foundation
import Testing
@testable import Dotterel

private let fixtures = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().appending(path: "../../../fixtures").standardized

func fixture(_ image: String) throws -> Picture {
    try .decode(Data(contentsOf: fixtures.appending(path: "images/\(image)")))
}

struct SharedCase: CustomTestStringConvertible {
    let name: String
    let image: String
    let options: [String]
    var testDescription: String { name }

    static let all: [SharedCase] = {
        let text = try! String(contentsOf: fixtures.appending(path: "cases.txt"), encoding: .utf8)
        return text.split(separator: "\n").filter { !$0.hasPrefix("#") }.map {
            let fields = $0.components(separatedBy: "\t")
            return SharedCase(name: fields[0], image: fields[1], options: Array(fields.dropFirst(2)))
        }
    }()
}

/// The renders both engines have to reproduce (fixtures/cases.txt).
@Test(arguments: SharedCase.all)
func reproducesTheSharedRender(_ shared: SharedCase) throws {
    var o = RenderOptions(color: .none)
    var size: (width: Int?, height: Int?)
    var rest = shared.options[...]
    while let flag = rest.popFirst() {
        if flag == "--invert" {
            o.adjust.invert = true
            continue
        }
        let next = rest.popFirst()
        let value = try #require(next)
        switch flag {
        case "--style": o.style = try #require(Style(rawValue: value))
        case "--width": size.width = Int(value)
        case "--height": size.height = Int(value)
        case "--color": o.color = try #require(ColorDepth(rawValue: value))
        case "--color-target": o.target = try #require(ColorTarget(rawValue: value))
        case "--palette": o.palette = Palette.named(value)
        case "--dither": o.dither = Dither(rawValue: value)
        case "--chars": o.chars = value
        case "--brightness": o.adjust.brightness = try #require(Float(value))
        case "--contrast": o.adjust.contrast = try #require(Float(value))
        case "--gamma": o.adjust.gamma = try #require(Float(value))
        case "--saturation": o.adjust.saturation = try #require(Float(value))
        case "--background": o.background = try #require(RGB(hex: value))
        default: Issue.record("cases.txt uses \(flag), which this test does not read")
        }
    }
    let width = try #require(size.width)
    o.size = size.height.map { .exact(columns: width, rows: $0) } ?? .width(width)

    let canvas = try fixture(shared.image).render(o)
    let drawn = o.color == .none ? canvas.text : canvas.ansi(o.color)
    let expected = try String(contentsOf: fixtures.appending(path: "renders/\(shared.name).ans"), encoding: .utf8)
    #expect(Array(drawn.utf8) == Array(expected.utf8))
}

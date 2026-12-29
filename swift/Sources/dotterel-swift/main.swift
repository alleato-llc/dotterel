// The Swift engine behind the part of `dotterel`'s command line that decides
// what the art looks like, so scripts/parity.py can ask both for the same
// thing. It writes what `dotterel` does for the same arguments.
//
// With no arguments it answers one request per line of input (tab-separated
// arguments, answers ended by a NUL): starting a process for each is slow.
import Dotterel
import Foundation

struct Usage: Error, CustomStringConvertible {
    let description: String
}

func render(_ arguments: [String]) throws -> String {
    var options = RenderOptions(color: .none)
    var image: String?
    var width: Int?
    var height: Int?
    var rest = arguments[...]
    while let flag = rest.popFirst() {
        func value<T>(_ parse: (String) -> T?) throws -> T {
            guard let text = rest.popFirst(), let value = parse(text) else {
                throw Usage(description: "bad or missing value for \(flag)")
            }
            return value
        }
        switch flag {
        case "--style": options.style = try value(Style.init(rawValue:))
        case "--width": width = try value { Int($0) }
        case "--height": height = try value { Int($0) }
        case "--color": options.color = try value(ColorDepth.init(rawValue:))
        case "--palette": options.palette = try value(Palette.named)
        case "--color-target": options.target = try value(ColorTarget.init(rawValue:))
        case "--chars": options.chars = try value { $0 }
        case "--dither": options.dither = try value(Dither.init(rawValue:))
        case "--brightness": options.adjust.brightness = try value { Float($0) }
        case "--contrast": options.adjust.contrast = try value { Float($0) }
        case "--gamma": options.adjust.gamma = try value { Float($0) }
        case "--saturation": options.adjust.saturation = try value { Float($0) }
        case "--invert": options.adjust.invert = true
        case "--background": options.background = try value(RGB.init(hex:))
        case "--cell-aspect": options.cellAspect = try value { Float($0) }
        case "--edge-threshold": options.edgeThreshold = try value { Float($0) }
        case _ where flag.hasPrefix("-"): throw Usage(description: "unknown option \(flag)")
        default: image = flag
        }
    }
    guard let image else { throw Usage(description: "no input image was given") }
    switch (width, height) {
    case (let w?, let h?): options.size = .exact(columns: w, rows: h)
    case (let w?, nil): options.size = .width(w)
    case (nil, let h?): options.size = .height(h)
    case (nil, nil): break
    }
    let canvas = try Picture.decode(Data(contentsOf: URL(fileURLWithPath: image))).render(options)
    return options.color == .none ? canvas.text : canvas.ansi(options.color)
}

func write(_ text: String) {
    FileHandle.standardOutput.write(Data(text.utf8))
}

let arguments = Array(CommandLine.arguments.dropFirst())
if arguments.isEmpty {
    while let line = readLine() {
        do {
            write(try render(line.components(separatedBy: "\t")) + "\0")
        } catch {
            write("error: \(error)\n\0")
        }
    }
} else {
    do {
        write(try render(arguments))
    } catch {
        FileHandle.standardError.write(Data("error: \(error)\n".utf8))
        exit(1)
    }
}

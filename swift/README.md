# dotterel for Swift

The dotterel engine, written in Swift: an image in, a grid of coloured
characters out. No dependencies beyond the system's frameworks.

```swift
.package(url: "https://github.com/alleato-llc/dotterel.git", branch: "main")
// target: .product(name: "Dotterel", package: "dotterel")
```

```swift
import Dotterel

let picture = try Picture.decode(data)              // PNG, JPEG, GIF, WebP, BMP, TIFF
var options = RenderOptions(style: .half, size: .fit(columns: 40, rows: 20))
let canvas = try picture.render(options)

print(canvas.ansi())                                // or .text, or read the cells:
canvas[0, 0].character; canvas[0, 0].fg; canvas[0, 0].bg
```

`RenderOptions` has the same options as the `dotterel` command line (style,
size, colour depth, palette, dithering, tone, background) and the same defaults,
except that colour starts at 24-bit.

## What it has, and what it does not

All eight styles, the colour depths, palettes, dithering and adjustments, with
text and ANSI output. It writes what the Rust engine writes, byte for byte, for
the same pixels: see [the shared fixtures](../fixtures/README.md).

- **Rust only**: PNG, HTML and SVG output, the command line, the terminal UI and
  the window.
- **Glyph matching** knows printable ASCII, block and braille characters. The Rust
  engine can match any character in JetBrains Mono.
- **Photos can differ by a hair.** JPEGs are decoded by the system here and by a
  Rust library there; on the ones tried, colours were at most 1 out of 255 apart.
- **Decoding needs an Apple platform** (it uses ImageIO). `Picture(width:height:rgba:)`
  takes pixels from anywhere. Only macOS is tested.

## Building

The manifest is at the top of the repository, because Swift Package Manager only
finds it there in a repository it fetches. From the top:

```sh
swift test
scripts/parity.py      # compares it with the Rust engine; needs both toolchains
```

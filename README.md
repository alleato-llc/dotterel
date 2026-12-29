# dotterel

Turn images into text art: ASCII ramps, Unicode block mosaics (half blocks,
quadrants, sextants, octants), braille, edge line art, and glyph matching
(the character whose *shape* best fits each cell), in monochrome, 16, 256 or
24-bit colour. A `dotterel` command line, an interactive terminal UI
(`dotterel tui`), and a `dotterel-gui` window with a live preview that saves PNG.

The same engine runs in the browser and Node as a TypeScript package
(`ts/`), which the landing page's demo (`web/`) uses.

## Command line

```sh
dotterel cat.jpg                                   # fits the terminal, in the colour it supports
dotterel cat.jpg -s sextant -w 100                 # two-colour block mosaic
dotterel cat.jpg -s glyph --color-target both      # shape-matched characters on fitted backgrounds
dotterel cat.jpg -s braille -c none --invert       # dark dots for a light background
dotterel cat.jpg -s edges --edge-threshold 0.2     # line art
dotterel cat.jpg -s ramp --chars " .oO@" -o cat.txt
dotterel cat.jpg -s half -p gameboy -o cat.png     # four greens, drawn as PNG
dotterel styles                                    # every style, and what a terminal needs for it
dotterel palettes
```

- **Output** goes to stdout: ANSI in a terminal, plain text when piped
  (unless you ask for colour). `-o` writes a file whose extension picks the
  format: `.txt`, `.ans`, `.png`, `.html`, `.svg`. Existing files need
  `--force`; the input image is never replaced.
- **Colour** (`-c auto|none|16|256|truecolor`) follows `COLORTERM`/`TERM` and
  honours `NO_COLOR`. `-p` snaps to a palette; `-d` dithers
  (`floyd-steinberg`, `atkinson`, `bayer4`, `bayer8`).
- **Tone**: `--brightness`, `--contrast`, `--gamma`, `--saturation`,
  `--invert`, `--background` (what transparency becomes).
- `--json` (with `-o`) reports what was written.

Results go to stdout and everything else to stderr; the exit code is 1 on any error.

## Terminal UI

`dotterel tui [image]` uses the terminal as the preview: settings on the
left, the art filling the rest, redrawn as you change them.

| Key | Does |
|---|---|
| ↑ ↓ (j k) | choose a setting |
| ← → (h l) | change it |
| Enter | edit a text setting (image path, characters, save path), or toggle |
| o / s | open an image / save, by typing a path |
| r | reset the adjustments |
| Tab | hide the panel for a full-width picture |
| q, Esc | quit |

Saving writes what is on screen (same columns) in the format of the name you
type; an existing file needs Enter a second time.

## Window

Download the desktop app from the
[latest release](https://github.com/alleato-llc/dotterel/releases): a signed
`dotterel.dmg` for every Mac, or a single portable program for Windows or
Linux (`dotterel-gui-<os>-<arch>`, unsigned; on Linux, mark it executable).
Or build it yourself (below).

`dotterel-gui [image]` opens a window: choose or drop an image, shape the art
with the controls on the left, and the preview on the right is exactly the
PNG that **Save…** writes (or `.txt`/`.ans`/`.html`/`.svg`, by the name you
give). **Copy text** and **Copy ANSI** put the art on the clipboard.

![The dotterel window: settings on the left, a photo drawn in octant blocks on the right](web/public/screenshots/octant-light.png)

## What to expect

- Sextants need a font with Unicode 13 legacy-computing characters, and octants
  one with Unicode 16, which few terminal fonts have yet. PNG output draws every
  block, mosaic and braille character itself, so it always shows them.
- Glyph matching is exact in PNG (dotterel's own font, JetBrains Mono) and
  close in a terminal (your font).
- 16-colour output takes its colours from your terminal theme.

## TypeScript

`@dotterel/ts` is the engine compiled to WebAssembly, behind a typed API; it
draws what the CLI draws with the same options. See [ts/README.md](ts/README.md).

```ts
const picture = Picture.decode(bytes);
const png = picture.render("png", { style: "octant", columns: 100 });
```

## Swift

The `Dotterel` library is the engine written again in Swift, with no
dependencies. It draws exactly what the command line draws; see
[swift/README.md](swift/README.md).

```swift
let picture = try Picture.decode(data)
print(try picture.render(RenderOptions(style: .half)).ansi())
```

## Repository

| Path | What |
|---|---|
| `rust/` | the engine (`dotterel-core`), the CLI, the TUI, the window, and the WebAssembly bindings (`rust/wasm`) |
| `swift/` | the engine as a Swift library (its `Package.swift` is at the top) |
| `fixtures/` | renders both engines have to reproduce |
| `ts/` | `@dotterel/ts`, the TypeScript package over the WebAssembly build |
| `web/` | the landing page, with an in-browser demo |
| `scripts/site.sh` | redraws the landing page's pictures with the CLI |

## Building

dotterel's window uses [rime](https://github.com/alleato-llc/rime), checked
out beside this repository (`../rime`).

```sh
cd rust
cargo build --release        # rust/target/release/dotterel and dotterel-gui
```

The Swift library needs neither Rust nor rime: `swift build` at the top.

## License

MIT. The embedded JetBrains Mono font is under the SIL Open Font License 1.1
(`rust/crates/dotterel-core/assets/OFL.txt`).

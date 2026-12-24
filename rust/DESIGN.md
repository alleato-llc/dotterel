# dotterel: design

dotterel turns an image into text art: plain ASCII, Unicode block and braille
mosaics, and art built by matching glyph shapes, in monochrome or color. It has
one engine and two frontends: the `dotterel` CLI and the `dotterel-gui` window
(iced, through rime), plus a terminal UI (`dotterel tui`) added after the
first build, when it turned out the terminal makes a natural live preview.

Priorities, decided:

1. **The terminal comes first.** ANSI output on stdout is the primary target;
   plain text is what you get when color is off or the output is piped.
2. **"Complex" means both** rich color blocks (half-blocks, quadrants,
   sextants, octants) *and* glyph matching (picking the character whose shape
   fits the cell). Blocks come first because they need no font work.
3. **PNG is the GUI's export**, rendered by the core with an embedded font, so
   the preview and the saved file are the same pixels. HTML and SVG come later.

## The pipeline

```
bytes ─ load ─ prepare ─ style ─ color ─▶ Canvas ─ export ─▶ text | ANSI | PNG | (HTML, SVG)
```

Everything before `Canvas` is the conversion; everything after reads only the
`Canvas`. A new style never touches an exporter, and a new exporter never
touches a style.

```rust
pub struct Canvas { width: usize, height: usize, cells: Vec<Cell> }
pub struct Cell { ch: char, fg: Option<Rgb>, bg: Option<Rgb> }
```

### 1. Load (`load`)

Decode with `image`; apply EXIF orientation; flatten alpha onto a chosen
background (or keep it as "no background" for formats that can say so). The
input is untrusted: dimensions are capped before decoding, and decoding goes
through one function with a deadline, as in katydid.

### 2. Prepare (`grid`, `adjust`, `dither`)

- **Grid.** A requested width (or height, or "fit the terminal") becomes a
  cell grid, and each cell a block of source pixels. Cells are not square:
  `cell_aspect` (width / height, about 0.5 in terminals) corrects for it. The
  GUI and PNG know it exactly from the embedded font. The cell count is
  capped.
- **Sub-pixels.** Each style declares how many dots a cell holds (1×1 for a
  ramp, 1×2 for half-blocks, 2×4 for braille and octants). The image is
  resampled once to `cols·sx × rows·sy` with a box/Lanczos filter.
- **Adjustments.** Brightness, contrast, gamma, saturation, invert. Luminance
  is computed in linear light.
- **Dithering.** None, Floyd–Steinberg, Atkinson, ordered (Bayer 4×4 / 8×8).
  It applies to whatever the style quantizes: ramp levels, on/off dots, or
  palette colors.

### 3. Styles (`style/`)

| Style | Cell holds | Picks the character by | Color |
|---|---|---|---|
| `ramp` | 1×1 | luminance → index into a ramp (built-in or custom string) | fg |
| `half` (`▀▄█`) | 1×2 | the two pixels | fg + bg: two colors per cell |
| `quadrant` (`▖▗▘▝▚…`) | 2×2 | split the four pixels into two colors | fg + bg |
| `sextant` (U+1FB00) | 2×3 | same, six pixels | fg + bg |
| `octant` (U+1CD00) | 2×4 | same, eight pixels | fg + bg |
| `braille` (U+2800) | 2×4 | dots on where dark (after dithering) | fg |
| `edges` | 1×1 + gradient | Sobel direction → `\| / - \ _`, with ramp fill where flat | fg |
| `glyph` | font cell (e.g. 8×16) | the glyph whose rendered bitmap best fits the cell | fg (+ bg) |

**Two-color mosaics** (quadrant/sextant/octant) are a tiny clustering problem
per cell: split its pixels into two groups (try each partition for 4 or 6
pixels; 2-means for 8), color each group with its mean, and the partition is the
character. This is how a mosaic gets sharp edges *and* color.

**Glyph matching** renders every candidate glyph of the embedded monospace font
into a bitmap once (the glyph atlas), then for each cell picks the glyph that
minimizes the error against the cell's luminance block, after normalizing
mean and contrast so it matches shape and not just brightness. With color it
also solves for the best fg/bg pair. Rough cost: 200×100 cells × 95 glyphs ×
128 px ≈ 250M multiply-adds, which runs well under a second with `rayon`. A
coarse prefilter (compare 4×8 downsampled bitmaps first, then refine the best
few) keeps larger charsets (block and box-drawing characters) affordable.

Styles can be layered later (edges over a ramp fill); the `Canvas` makes that
a merge of two canvases, not a new style.

### 4. Color (`color/`)

- **Depth:** `none`, `ansi16`, `ansi256`, `truecolor`. The CLI picks the
  default from the terminal (`COLORTERM`, `NO_COLOR`, whether stdout is a
  TTY); `--color` overrides.
- **Target:** `fg`, `bg` or both (two-color styles always use both when color
  is on).
- **Quantization** to a palette happens in **Oklab**, where distance tracks
  what the eye sees; RGB distance picks visibly wrong neighbours. Palettes are
  data (the xterm 256 cube, the 16 ANSI defaults, and named palettes such as
  a 4-shade Game Boy set), so adding one adds no code.
- **Cell color** is the mean of the cell's pixels, in linear light.

### 5. Export (`export/`)

| Format | Notes |
|---|---|
| text | characters only; color is dropped |
| ANSI | SGR escapes, emitting a code only when fg/bg changes; reset at each line end |
| PNG | the core draws the canvas with the embedded font, one exact cell size; the GUI preview uses this same function |
| HTML (later) | `<pre>` with run-merged spans, font embedded as a data URL |
| SVG (later) | `<text>` runs and `<rect>` backgrounds |

The output format follows the `-o` extension unless `--format` says otherwise;
with no `-o`, ANSI goes to a terminal and text to a pipe.

### The application layer

As in katydid, frontends decide nothing:

- `RenderForm::plan` validates a request (input present, width in range,
  format matches the output path, colors the format can carry) and is the
  only place that does.
- `report` holds the sentences every frontend shows.
- `storage` has the `Source` / `Sink` traits, `Disk` (atomic writes) and
  `Memory` (tests). No overwrite without consent, never the input file.

## Frontends

**CLI** (`dotterel`):

```sh
dotterel cat.jpg                                  # fit the terminal, best style and color it supports
dotterel cat.jpg --style sextant --width 100
dotterel cat.jpg --style glyph --color ansi256 --dither atkinson
dotterel cat.jpg --style ramp --ramp " .:-=+*#%@" --invert -o cat.txt
dotterel cat.jpg --style braille -o cat.png       # PNG, drawn by the core
dotterel styles | palettes                        # what is available
```

Results on stdout, everything else on stderr; `--json` for scripts.

**GUI** (`dotterel-gui`): open or drop an image; controls on the left (style
segmented control, width slider, color depth, palette, ramp text field, dither
select, adjustment sliders, invert toggle); the preview on the right. The
preview is the core's PNG renderer shown as an image: thousands of
individually colored text spans would be slow in iced, and this way the
preview *is* the export. Conversion runs off the UI thread, debounced while a
slider moves, against a cached downscale of the source. Save as PNG (and
text/ANSI), copy as text or ANSI. `App::step` returns `Effect`s; tests drive
it through `rime::testing::Harness`.

## Crates

```
crates/dotterel-core       engine + application layer (no unsafe, no I/O outside storage)
crates/dotterel-cli        clap grammar → RenderForm → service → output
crates/dotterel-gui        rime/iced window
crates/dotterel-fixtures   generated test images (dev-only; must not depend on core)
```

Expected dependencies: `image`, `fast_image_resize` (or `image`'s resize),
`rayon`, `fontdue` (glyph atlas and PNG drawing), `png`, `thiserror`; CLI:
`clap`, `anstream`/`terminal_size`; GUI: `rime`, `iced`, `rfd`. Font: an
OFL-licensed monospace with good block/braille/sextant coverage (candidates:
JetBrains Mono, Iosevka, Cascadia Code; check legacy-computing coverage
before choosing), embedded with its license.

**TUI** (`dotterel tui [IMAGE]`): settings in a panel on the left, the art
filling the rest of the terminal and redrawn on every change; ↑↓ select,
←→ change, Enter edits text fields (image path, characters, save path), Tab
hides the panel. It renders synchronously against a copy of the image
shrunk to 2048 px (a few milliseconds a frame); saving uses the full image
at the preview's column count, and asks (Enter again) before replacing.

## Decisions made while building

- **Glyph matching scores tone and shape separately.** Plain squared error
  rewards `_` and descenders for inking the empty top and bottom of a cell.
  The score is the tone difference (glyph mean ink against cell lightness,
  white meeting the densest glyph) plus one minus their correlation,
  weighted by how much structure the cell has. Colours are then fitted to
  the chosen glyph by least squares.
- **Single-colour styles paint ink at full brightness.** The character
  already says how bright a cell is; colouring it with the cell's mean
  darkened it twice. The foreground keeps the hue and saturation at full
  value (`style::vivid`).
- **Block, mosaic and braille characters are drawn, not typeset**, in PNG
  and in glyph matching, as modern terminals do: they tile exactly and no
  font's coverage matters. The octant table comes from Unicode 16's names,
  with the 26 patterns Unicode encodes as older characters filled in.
- **The GUI preview is the PNG renderer**, capped at 4096 px on its long
  side (a smaller font past that); saving uses the chosen size.
- **Colour is opt-in when piped**: auto colour is none unless stdout is a
  terminal, so redirected output is plain text. A named palette is a request
  for colour.
- **256-colour output uses only the fixed cube and grays**, never the first
  16 entries, which terminal themes redefine.

## Honest limits

- How terminal output looks depends on the user's font. Sextants (Unicode 13)
  and especially octants (Unicode 16) are missing from many fonts; `ascii` is
  always available as a guarantee, and `styles` says which need what.
- Glyph matching is exact in PNG (our font) and approximate in a terminal
  (theirs).
- `ansi16` colors depend on the terminal's theme.
- Plain text has no color; color needs ANSI or PNG (later HTML/SVG).

## Phases

Phases 1–5 are built; phase 6's HTML and SVG exports are too.

1. **Core MVP + CLI.** Load, grid with aspect correction, `ramp`, text and
   ANSI (monochrome) to stdout, `Source`/`Sink`, `RenderForm`.
2. **Color + blocks.** Oklab, the three depths, palettes, `half`, `quadrant`,
   `sextant`, `octant`, colored ANSI.
3. **More styles.** Dithering, `braille`, `edges`.
4. **Glyph matching + PNG.** Embedded font, glyph atlas, `glyph`, the PNG
   renderer (and `-o x.png` in the CLI).
5. **GUI.** Window, live preview through the PNG renderer, save and copy.
6. **Later.** HTML and SVG, presets, layered styles, animated GIF input.

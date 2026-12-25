# Changelog

## Unreleased

- Releases: the desktop app ships as a signed, notarized universal macOS
  `dotterel.dmg` and portable Linux and Windows binaries (x86-64 and ARM64),
  built and published by salpa (`salpa.yaml`, `../.github/workflows/release.yml`).
  A release build on Windows opens no console window behind the app.

- Engine: decoding (PNG, JPEG, GIF, WebP, BMP, TIFF, with EXIF orientation and
  size limits), area-averaged resampling in linear light, Oklab adjustments,
  dithering (Floyd–Steinberg, Atkinson, Bayer 4/8).
- Styles: ramp, half, quadrant, sextant, octant, braille, edges, glyph.
- Colour: none, 16, 256, truecolor; named palettes (ansi16, xterm256,
  grayscale, gameboy, cga, pico8); foreground, background or both.
- Output: text, ANSI, PNG (embedded JetBrains Mono; exact block, mosaic and
  braille shapes), HTML, SVG.
- `dotterel` CLI, `dotterel-gui` window with live preview, save and copy.
- `dotterel tui`: the terminal as a live preview, with a settings panel.
- WebAssembly bindings (`wasm/`) for the TypeScript package (`../ts`);
  every option is optional, so the core keeps its defaults.

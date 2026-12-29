# CLAUDE.md

This is the `swift/` part of the dotterel monorepo (see the top-level
[CLAUDE.md](../CLAUDE.md)): the engine again, in Swift, as a library. Rust is
the reference. Run `swift` from the repository's root, where `Package.swift` is.

## Map

`Sources/Dotterel`: `Decode` (the only way in for untrusted bytes) → `Picture` →
`Render` (options, checks and the pipeline: `Grid` sizes, `Raster` resamples,
`Adjust` applies tone, `Style` and its files draw, `Color` quantizes) → `Canvas`
→ `Export`. The files follow `rust/crates/dotterel-core/src/`; read the Rust one
beside the Swift one when changing either.

`Sources/dotterel-swift` is for `scripts/parity.py` only, not a second CLI.

Generated, never edited: `MosaicTables.swift` (`rust/scripts/mosaic_tables.py`)
and `GlyphTable.swift` (`scripts/glyph_table.py`).

## Invariants

- **Same pixels, same bytes.** Arithmetic is `Float` in the Rust order: reordering
  a sum, or using `Double` for one step, changes which character wins a near tie.
- **Input images are untrusted**: type and dimensions are checked before decoding.
- **Errors are worded as the Rust engine words them.**
- No dependencies.

## Gate

```sh
swift test && scripts/parity.py
```

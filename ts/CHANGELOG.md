# Changelog - ts

Changes to the TypeScript package (`@dotterel/ts`). Format:
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- The package: the engine compiled to WebAssembly (`src/wasm/`, built from
  `../rust/wasm` by `npm run build:wasm`) behind a typed API: `load` and
  `loadSync`, `Picture.decode`, `Picture.render(format, options)`,
  `Picture.text`, and the engine's own `styles()`, `palettes()` and
  `dithers()`. Options left out are chosen by the engine.
- Tests in Node (vitest) against generated images: the menus, the defaults,
  each format, palettes, and the engine's errors.

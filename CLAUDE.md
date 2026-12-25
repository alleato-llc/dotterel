# CLAUDE.md

This is the dotterel monorepo: image to text art (ASCII, Unicode blocks,
braille, glyph matching), in monochrome or colour. `README.md` is the
user-facing description. It has three parts:

- `rust/`: the engine (`dotterel-core`) and the native frontends: the
  `dotterel` CLI (which hosts the TUI as `dotterel tui`) and the
  `dotterel-gui` window. It also holds `wasm/`, the WebAssembly bindings over
  the engine. All Rust work, invariants and the gate are in `rust/CLAUDE.md`.
  Run cargo from inside `rust/`.
- `ts/`: the TypeScript package (`@dotterel/ts`), for the browser and Node.
  It is the engine itself, compiled from `rust/wasm` into `ts/src/wasm/`
  (committed, so nothing downstream needs Rust), behind a typed API:
  `load`, `Picture.decode`, `Picture.render(format, options)`, `styles()`,
  `palettes()`, `dithers()`. Run npm from inside `ts/`.
- `web/`: the landing page, an Astro site with an in-browser demo, modeled on
  katydid's and dorado's. It imports the package as `@ts/...`. Its own rules
  are in `web/CLAUDE.md`.

`scripts/site.sh <photo>` rewrites every picture on the landing page with the
release CLI, and the window captures with the GUI's headless `shot` example
(`rust/crates/dotterel-gui/examples/shot.rs`).

## One engine

Everything that decides anything lives in `rust/crates/dotterel-core`, and
every frontend, the TypeScript package and the demo included, maps its input
to a `RenderForm` and shows what the core draws. That holds across languages:

- **Never reimplement or approximate any of the engine in TypeScript.** A new
  style, palette, option or rule goes in Rust; the TypeScript side gains it by
  rebuilding the WebAssembly (`npm run build:wasm` in `ts/`) and, if it is a
  new option, by passing it through `rust/wasm` and `ts/src/index.ts`.
- **Options left out stay out.** The bindings take every option as optional,
  and the TypeScript API passes `undefined` through, so the core's defaults
  (the style, the width, the colour for the format) are the only defaults.
- **Menus come from the engine.** `styles()`, `palettes()` and `dithers()` read
  the core's own lists; do not copy them into TypeScript.
- **The core's errors are shown as it words them.**

After changing the engine: run the Rust gate, rebuild the WebAssembly, run the
TypeScript tests, and rerun `scripts/site.sh` if a style, palette or the
renderer changed (or the window, for its captures).

## Gates

```sh
(cd rust && cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
(cd ts && npm run typecheck && npm test)
(cd web && npx tsc --noEmit -p . && npm run build)
```

`.github/workflows/ci.yml` runs all three. Shared conventions: no em dashes in
prose; comments explain why; no invented numbers (a figure on the page or in
the README comes from a real run); be honest about limits (font coverage, 16
colours following the terminal's theme).

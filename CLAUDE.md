# CLAUDE.md

This is the dotterel monorepo: image to text art (ASCII, Unicode blocks,
braille, glyph matching), in monochrome or colour. `README.md` is the
user-facing description. Its parts:

- `rust/`: the engine (`dotterel-core`) and the native frontends: the
  `dotterel` CLI (which hosts the TUI as `dotterel tui`) and the
  `dotterel-gui` window. It also holds `wasm/`, the WebAssembly bindings over
  the engine. All Rust work, invariants and the gate are in `rust/CLAUDE.md`.
  Run cargo from inside `rust/`.
- `swift/`: a second engine, a Swift library that draws exactly what the Rust one
  does. Its rules are in `swift/CLAUDE.md`; its manifest, `Package.swift`, is at
  the root because Swift Package Manager looks only there. Run swift from the root.
- `fixtures/`: the renders both engines have to reproduce (`fixtures/README.md`).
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

## Two engines, one behaviour

Rust is the reference and Swift follows it. A change to what the art looks like
(a style, a palette, an option, a rule) lands in both, with its renders
(`scripts/parity.py --write`) in the same commit, and `scripts/parity.py` has to
find no differences.

Everywhere else there is one engine. What decides anything lives in
`rust/crates/dotterel-core`, and every frontend, the TypeScript package and the demo included, maps its input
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

After changing the engine: run the Rust gate, bring `swift/` along, rebuild the WebAssembly, run the
TypeScript tests, and rerun `scripts/site.sh` if a style, palette or the
renderer changed (or the window, for its captures).

## Gates

```sh
(cd rust && cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
swift test && scripts/parity.py
(cd ts && npm run typecheck && npm test)
(cd web && npx tsc --noEmit -p . && npm run build)
```

`.github/workflows/ci.yml` runs all four.

## Releases

The desktop app ships from `.github/workflows/release.yml`, modelled on
soroban's Rust track and driven by salpa with `rust/salpa.yaml`: a signed,
notarized universal `dotterel.dmg`, and portable `dotterel-gui-<os>-<arch>`
binaries for Linux and Windows (x86-64 and ARM64), on one `rust-vX.Y.Z`
GitHub release. Every push to `main` that touches `rust/` cuts one (patch
bump; `#minor` or `#major` in the head commit's message bumps more), so put
`[skip ci]` in a commit there that should not (docs, a changelog edit, tests
only), and write the change under `## Unreleased` in `rust/CHANGELOG.md` in
the same commit. The macOS leg needs the five Apple signing secrets on the
repository (the workflow's header names them); the run checks for them
before it tags anything. The release ends by redeploying the page, whose
download links (`web/src/lib/releases.ts`) come from the newest release.
The app icon in the bundle is `rust/crates/dotterel-gui/packaging/AppIcon.icns`;
`scripts/icns.sh` redraws it from the SVG. Shared conventions: no em dashes in
prose; comments explain why; no invented numbers (a figure on the page or in
the README comes from a real run); be honest about limits (font coverage, 16
colours following the terminal's theme).

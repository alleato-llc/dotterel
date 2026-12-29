# CLAUDE.md

This is the `web/` part of the dotterel monorepo: the landing page. The tool
it advertises is the Rust workspace in `../rust`, and the demo runs it through
the TypeScript package in `../ts` (see the top-level [CLAUDE.md](../CLAUDE.md)).

## What this is

A static [Astro](https://astro.build/) 5 site with the `@astrojs/preact`
integration and TypeScript, deliberately mirroring the sibling `katydid`,
`foxtrot` and `dorado` sites (same stack, same theme-toggle pattern, same
stylesheet structure and class names) so they stay one family.

- `astro.config.mjs` sets `build: { format: "file" }` so routes emit flat
  `name.html` files for static hosts.
- `src/layouts/Layout.astro` is the shared shell. An inline script resolves the
  theme before first paint: a stored choice (`localStorage["dotterel-theme"]`)
  wins, otherwise it follows the system and keeps following it until the user
  picks.
- `src/components/ThemeToggle.tsx` is a Preact island (`client:load`) that
  flips and persists the theme.
- `src/styles/global.css` is the design system: two themes via the `data-theme`
  attribute on `:root`, with CSS custom properties. The theme is **dorado's,
  value for value** (warm sand and teal in light, deep sea and aqua in dark, a
  gold accent as `--gold`), and so are the demo's rules. If dorado's palette
  changes, change it here too. The art gallery rules are this site's.
- `src/pages/index.astro` is the page. Its content is data at the top of the
  file (styles, colour depths, palettes, frontends, languages) rendered by the markup
  below.
- `src/components/Demo.tsx` is the in-browser demo (a `client:only="preact"`
  island). It runs the real engine through the sibling TypeScript package
  (`../ts`, imported as `@ts/...` by a Vite alias in `astro.config.mjs`;
  `server.fs` is widened to the repo root so dev can read it). The package
  has no runtime dependencies, so the site still builds from `web/` alone.
  The demo is one more frontend, so the frontend rule holds: its controls
  become the package's render options, the core plans and draws, and the
  picture shown is the core's PNG export. Its menus come from the engine. Do
  not reimplement or approximate any of the engine here; see the top-level
  CLAUDE.md.
- `public/art/` holds every picture on the page, `public/screenshots/` the
  desktop window (a light and a dark capture of each, shown by theme with
  `.shot-light` / `.shot-dark`; the repo README links `octant-light.png`), and
  `public/demo/photo.jpg` the demo's starting picture. All of it is real dotterel output written by
  `../scripts/site.sh <photo>`; rerun it when a style, a palette or the
  renderer changes, and when the window changes. The published pictures are from the maintainer's own
  photo; never use a photo you may not publish.
- `public/favicon.svg` is a copy of the app icon,
  `../rust/crates/dotterel-gui/assets/icon.svg`, and `public/apple-touch-icon.png`
  its 180-pixel raster for iOS. Change the icon there and copy it here.

## Conventions

- No em dashes anywhere.
- The copy is persuasive but truthful, and honest about limits: which fonts
  show sextants and octants, that 16 colours follow the terminal's theme,
  that glyph matching is exact only in PNG.
- No invented numbers. A size or count on the page comes from a real run
  (the gallery's "48 columns", the hero's "120 columns").
- Keep the stack minimal: Astro + Preact + TypeScript. Do not add a UI
  framework or dependencies without asking first.
- `REPO` in `src/pages/index.astro` is the single source for the repository
  URL; update it there.

## Verify

```
npm install
npm run build
npx tsc --noEmit -p .
```

A successful build (static output in `dist/`) and a clean type check are the
checks. Then look at it in both themes and at a phone width, and use the demo:
a rendered page is the one artifact no build step inspects.

## Deploy

A push to `main` that touches `web/`, `ts/src/` (or `salpa.yaml`, or the
workflow) deploys the page to `dotterel.alleato.dev`:
`.github/workflows/deploy-site.yml` runs `salpa deploy`, which builds `web/`,
syncs `web/dist` to the bucket and invalidates CloudFront, as `../salpa.yaml`
says. The bucket, the CDN and the deploy role are provisioned in the
infrastructure repo (`nycjv321-infrastructure`, `projects/dotterel`).

The download buttons (`src/components/Download.tsx`, matched to the visitor's
platform) link the newest `rust-v*` release's fixed asset names, looked up
when the page is built (`src/lib/releases.ts`); with no release, or no
network, they fall back to the source build or the Releases page, and the
build never fails. `../.github/workflows/release.yml` redeploys the page at
the end of every release so the links follow it.

# Changelog - web

Changes to the **landing page only** (`web/`, the Astro site). Site conventions
are in [web/CLAUDE.md](CLAUDE.md). Format:
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- A section on using the engine from Rust, Swift and TypeScript: where each runs,
  what it has, and the same few lines in each.

- Download buttons for the desktop app, matched to the visitor's platform,
  in the hero and the desktop section, linking the newest release (looked up
  at build time; the source build until there is one). The desktop section,
  now "The desktop app", comes before the browser demo, which is introduced
  as a taste of it.

- The landing page, on the same stack and stylesheet structure as the sibling
  katydid, foxtrot and dorado sites, in dorado's theme: a hero of octant art,
  an in-browser demo, a gallery of the eight styles, colour depths and
  palettes, the three frontends, the pipeline, how it is tested, and how to
  build it.
- The desktop section: two captures of the desktop window (octant blocks in
  full colour, and quadrants in the PICO-8 palette), each in a light and a
  dark copy that follow the page's theme, and a Desktop link in the header.
- The demo runs the real engine through the TypeScript package (`../ts`,
  imported as `@ts/...`): open or drop an image, choose the
  style, width, colour, palette, dithering and invert, and save the art as
  PNG or HTML or copy it as text.
- Every picture is dotterel's own output, written by `../scripts/site.sh`.

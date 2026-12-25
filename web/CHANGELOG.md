# Changelog - web

Changes to the **landing page only** (`web/`, the Astro site). Site conventions
are in [web/CLAUDE.md](CLAUDE.md). Format:
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- The landing page, on the same stack and stylesheet structure as the sibling
  katydid, foxtrot and dorado sites, in dorado's theme: a hero of octant art,
  an in-browser demo, a gallery of the eight styles, colour depths and
  palettes, the three frontends, the pipeline, how it is tested, and how to
  build it.
- "Or on your desktop": two captures of the desktop window (octant blocks in
  full colour, and quadrants in the PICO-8 palette), each in a light and a
  dark copy that follow the page's theme, and a Desktop link in the header.
- The demo runs the real engine through the TypeScript package (`../ts`,
  imported as `@ts/...`): open or drop an image, choose the
  style, width, colour, palette, dithering and invert, and save the art as
  PNG or HTML or copy it as text.
- Every picture is dotterel's own output, written by `../scripts/site.sh`.

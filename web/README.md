# dotterel web

The landing page that advertises dotterel. A static [Astro](https://astro.build/)
site with a Preact theme toggle and an in-browser demo, on the same setup as
the sibling `katydid`, `foxtrot` and `dorado` sites.

## Develop

```
npm install
npm run dev         # local dev server
npm run build       # static output to dist/
npm run preview     # serve the built dist/
```

## The demo

The demo runs dotterel's engine in the browser through the sibling TypeScript
package, `../ts` (imported as `@ts/...`), which holds the WebAssembly build.
Images are converted in the visitor's tab and never uploaded.

## The pictures

Every picture on the page is dotterel's own output, written from one photo:

```
../scripts/site.sh <photo>   # macOS (uses sips); rebuilds public/art/ and public/demo/
```

Run it whenever a style, a palette or the renderer changes.

## Layout

- `src/pages/index.astro` : the page.
- `src/layouts/Layout.astro` : the shared shell (head, header, footer, theme
  bootstrap).
- `src/components/` : the theme toggle and the demo.
- `src/styles/global.css` : the design system (two themes, CSS custom
  properties).
- `public/` : served as-is (the icon, the art, the demo's photo).

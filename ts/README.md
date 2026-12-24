# @dotterel/ts

dotterel for TypeScript: the Rust engine, compiled to WebAssembly, behind a
typed API. It runs in the browser and in Node, and draws exactly what the
`dotterel` CLI draws with the same options, because it is the same code.

```ts
import { load, Picture, styles } from "@dotterel/ts";

await load(wasmUrl);                   // browser: the .wasm file's URL
// loadSync(readFileSync(wasmPath));   // Node: its bytes

const picture = Picture.decode(bytes); // PNG, JPEG, GIF, WebP, BMP or TIFF
const png = picture.render("png", { style: "octant", columns: 100 });
const text = picture.text({ style: "braille", columns: 60 });
picture.free();

styles(); // [{ name: "ramp", description, needs }, ...]
```

Formats are `text`, `ansi`, `png`, `html` and `svg`. Every option may be left
out, and the engine then chooses as the CLI does: the ramp style, 80 columns
for text and 100 for drawn formats, no colour in text and 24-bit otherwise.
Invalid requests throw the engine's own message ("unknown palette", "plain
text cannot carry colour", ...).

## Develop

```
npm install
npm test             # vitest, in Node, against the committed WebAssembly
npm run typecheck
npm run build:wasm   # rebuild src/wasm/ from ../rust/wasm (needs wasm-pack)
```

`src/wasm/` is generated but committed, so the package (and the landing page
that uses it) needs no Rust toolchain. Rebuild it after any change to the
engine. The build strips local paths from the binary.

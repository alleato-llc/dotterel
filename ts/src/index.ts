// dotterel for TypeScript: the Rust engine (dotterel-core), compiled to
// WebAssembly from `../rust/wasm` into `./wasm/`, behind a typed API.
//
// This package is a frontend like the CLI and the window, and keeps their
// rule: it decides nothing. Options left out are chosen by the core, the
// menus (styles, palettes, dithering) are read from the core, and the core's
// errors are thrown as it words them. Never reimplement any of the engine
// here: change it in Rust and run `npm run build:wasm`.

import init, {
  initSync,
  Picture as WasmPicture,
  styles as wasmStyles,
  palettes as wasmPalettes,
  dithers as wasmDithers,
  type InitInput,
  type SyncInitInput,
} from "./wasm/dotterel_wasm.js";

/** The output formats, as the CLI's `--format` names them. */
export type Format = "text" | "ansi" | "png" | "html" | "svg";
/** How many colours the output may use (the CLI's `--color`). */
export type ColorDepth = "none" | "16" | "256" | "truecolor";
/** What single-colour styles paint (the CLI's `--color-target`). */
export type ColorTarget = "fg" | "bg" | "both";
/** A style's name, as `styles()` lists them. */
export type Style = "ramp" | "half" | "quadrant" | "sextant" | "octant" | "braille" | "edges" | "glyph";

/** A render request. Anything left out is chosen by the core, as for the CLI. */
export interface RenderOptions {
  style?: Style;
  /** Columns. The core's default is 80 for text and ANSI, 100 for PNG, HTML and SVG. */
  columns?: number;
  color?: ColorDepth;
  /** A palette's name, from `palettes()`. */
  palette?: string;
  target?: ColorTarget;
  /** A dithering method's name, from `dithers()`. The core picks one per style when left out. */
  dither?: string;
  invert?: boolean;
}

export interface StyleInfo {
  name: Style;
  description: string;
  /** What a terminal needs to show this style. */
  needs: string;
}

export interface PaletteInfo {
  name: string;
  description: string;
}

/**
 * Loads the engine. In a browser, give the `.wasm` file's URL (or nothing, to
 * fetch it beside this module); in Node, give its bytes.
 */
export async function load(wasm?: InitInput): Promise<void> {
  await init(wasm === undefined ? undefined : { module_or_path: wasm });
}

/** Loads the engine from bytes already in hand, without waiting. */
export function loadSync(wasm: SyncInitInput): void {
  initSync({ module: wasm });
}

/** A decoded image, kept so it can be rendered many times without decoding again. */
export class Picture {
  private constructor(private readonly inner: WasmPicture) {}

  /** Decodes PNG, JPEG, GIF, WebP, BMP or TIFF bytes, within the core's size limits. */
  static decode(bytes: Uint8Array): Picture {
    return new Picture(new WasmPicture(bytes));
  }

  /** The art as `format`'s bytes: UTF-8 for text, ANSI, HTML and SVG. */
  render(format: Format, options: RenderOptions = {}): Uint8Array {
    const o = options;
    return this.inner.render(format, o.style, o.columns, o.color, o.palette, o.target, o.dither, o.invert);
  }

  /** The art as plain text, one line per row. */
  text(options: Omit<RenderOptions, "color" | "palette"> = {}): string {
    return new TextDecoder().decode(this.render("text", options));
  }

  /** Releases the decoded image. The picture cannot be used afterwards. */
  free(): void {
    this.inner.free();
  }
}

function rows(table: string): string[][] {
  return table.split("\n").map((line) => line.split("\t"));
}

/** The styles, with what each draws and what a terminal needs to show it. */
export function styles(): StyleInfo[] {
  return rows(wasmStyles()).map(([name, description, needs]) => ({
    name: name as Style,
    description,
    needs,
  }));
}

/** The built-in palettes. */
export function palettes(): PaletteInfo[] {
  return rows(wasmPalettes()).map(([name, description]) => ({ name, description }));
}

/** The dithering methods, by name. */
export function dithers(): string[] {
  return wasmDithers().split("\n");
}

/* tslint:disable */
/* eslint-disable */

/**
 * A decoded image, kept between renders so a control change does not
 * decode the file again.
 */
export class Picture {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Decodes PNG, JPEG, GIF, WebP, BMP or TIFF bytes, with the core's limits.
     */
    constructor(bytes: Uint8Array | number[]);
    /**
     * Renders the picture as `format` ("text", "ansi", "png", "html" or
     * "svg"). Every option may be left out (`undefined`), and then the core
     * chooses, as it does for the CLI: the ramp style, 80 columns for text
     * and 100 for drawn formats, no colour in text and 24-bit otherwise.
     */
    render(format: string, style?: string | null, columns?: number | null, color?: string | null, palette?: string | null, target?: string | null, dither?: string | null, invert?: boolean | null): Uint8Array;
}

/**
 * The dithering methods, by name.
 */
export function dithers(): string;

/**
 * The built-in palettes, one `name<TAB>description` line each.
 */
export function palettes(): string;

/**
 * The styles, one `name<TAB>description<TAB>needs` line each, so the page's
 * menu comes from the engine rather than a copy of it.
 */
export function styles(): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_picture_free: (a: number, b: number) => void;
    readonly dithers: () => [number, number];
    readonly palettes: () => [number, number];
    readonly picture_new: (a: number, b: number) => [number, number, number];
    readonly picture_render: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number, m: number, n: number, o: number) => [number, number, number, number];
    readonly styles: () => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;

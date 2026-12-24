import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { Picture, dithers, loadSync, palettes, styles } from "../src/index.ts";
import { gradientPng, pngSize } from "./png.ts";

beforeAll(() => {
  loadSync(readFileSync(new URL("../src/wasm/dotterel_wasm_bg.wasm", import.meta.url)));
});

const gradient = () => Picture.decode(gradientPng(320, 160));

describe("the menus come from the engine", () => {
  it("lists the eight styles in order, with what a terminal needs", () => {
    expect(styles().map((s) => s.name)).toEqual([
      "ramp", "half", "quadrant", "sextant", "octant", "braille", "edges", "glyph",
    ]);
    const octant = styles().find((s) => s.name === "octant");
    expect(octant?.needs).toMatch(/Unicode 16/);
  });

  it("lists the palettes and the dithering methods", () => {
    expect(palettes().map((p) => p.name)).toContain("gameboy");
    expect(palettes().every((p) => p.description.length > 0)).toBe(true);
    expect(dithers()).toEqual(["none", "floyd-steinberg", "atkinson", "bayer4", "bayer8"]);
  });
});

describe("rendering", () => {
  it("leaves the defaults to the core: a ramp, 80 columns, as text", () => {
    const lines = gradient().text().split("\n").filter((l) => l.length > 0);
    expect(lines.length).toBeGreaterThan(0);
    for (const line of lines) expect([...line]).toHaveLength(80);
  });

  it("draws dark on the left and bright on the right", () => {
    const [first] = gradient().text({ columns: 40 }).split("\n");
    expect([...first]).toHaveLength(40);
    // The core's default ramp, dark to bright.
    const ramp = " .:-=+*#%@";
    const levels = [...first].map((c) => ramp.indexOf(c));
    expect(levels.every((l) => l >= 0)).toBe(true);
    expect(levels[0]).toBeLessThanOrEqual(1);
    expect(levels[levels.length - 1]).toBe(ramp.length - 1);
    // Never darker further right.
    expect(levels.every((l, i) => i === 0 || l >= levels[i - 1])).toBe(true);
  });

  it("writes a PNG whose width follows the columns", () => {
    const pic = gradient();
    const narrow = pic.render("png", { style: "half", columns: 20 });
    const wide = pic.render("png", { style: "half", columns: 40 });
    expect([...narrow.slice(1, 4)].map((c) => String.fromCharCode(c)).join("")).toBe("PNG");
    expect(pngSize(wide)[0]).toBe(pngSize(narrow)[0] * 2);
  });

  it("writes 24-bit colour escapes in ANSI when asked", () => {
    const ansi = new TextDecoder().decode(
      gradient().render("ansi", { style: "half", columns: 20, color: "truecolor" }),
    );
    // A foreground (38) or background (48) colour given as r;g;b.
    expect(ansi).toMatch(/\x1b\[[34]8;2;\d+;\d+;\d+m/);
  });

  it("snaps to a palette", () => {
    const pic = gradient();
    const plain = pic.render("png", { style: "quadrant", columns: 20 });
    const gameboy = pic.render("png", { style: "quadrant", columns: 20, palette: "gameboy" });
    expect(gameboy).not.toEqual(plain);
  });
});

describe("the core's errors come through as it words them", () => {
  it("refuses colour in plain text", () => {
    expect(() => gradient().render("text", { color: "truecolor" })).toThrow(/plain text/);
  });

  it("refuses an unknown palette", () => {
    expect(() => gradient().render("png", { palette: "sepia" })).toThrow(/unknown palette/);
  });

  it("refuses an unknown style", () => {
    // @ts-expect-error: not a style, as untyped callers could pass
    expect(() => gradient().render("png", { style: "mosaic" })).toThrow(/unknown style/);
  });

  it("refuses bytes that are not an image", () => {
    expect(() => Picture.decode(new Uint8Array([1, 2, 3]))).toThrow(/not an image/);
  });

  it("refuses a width of zero", () => {
    expect(() => gradient().render("text", { columns: 0 })).toThrow(/at least 1/);
  });
});

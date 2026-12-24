// The in-browser demo: the real engine (dotterel-core, compiled to WebAssembly
// and wrapped by the sibling `ts/` package, `@ts/...`) turns a picture into
// text art, entirely client-side. The
// controls map to the same `RenderForm` the CLI and the window fill in, and
// the picture shown is the engine's own PNG export, so what you see here is
// what `dotterel -o art.png` writes with the same settings.
//
// Nothing about styles, palettes or validity is decided here: the menus come
// from the engine, and its errors are shown as it words them.

import { useEffect, useRef, useState } from "preact/hooks";
import {
  Picture,
  dithers,
  load,
  palettes,
  styles,
  type ColorDepth,
  type ColorTarget,
  type Format,
  type PaletteInfo,
  type Style,
  type StyleInfo,
} from "@ts/index";
import wasmUrl from "@ts/wasm/dotterel_wasm_bg.wasm?url";

const SAMPLE = "/demo/photo.jpg";
const COLORS: [ColorDepth, string][] = [
  ["truecolor", "24-bit"],
  ["256", "256 colours"],
  ["16", "16 colours"],
  ["none", "none"],
];
const TARGETS: [ColorTarget, string][] = [
  ["fg", "the character"],
  ["bg", "the background"],
  ["both", "both"],
];

type Settings = {
  style: Style;
  columns: number;
  color: ColorDepth;
  /** Empty for none. */
  palette: string;
  target: ColorTarget;
  /** Empty for the style's default. */
  dither: string;
  invert: boolean;
};

function errMsg(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

function download(bytes: Uint8Array, type: string, name: string) {
  const url = URL.createObjectURL(new Blob([bytes as BlobPart], { type }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export default function Demo() {
  const [ready, setReady] = useState(false);
  const [menus, setMenus] = useState<{ styles: StyleInfo[]; palettes: PaletteInfo[]; dithers: string[] }>();
  const [settings, setSettings] = useState<Settings>({
    style: "octant",
    columns: 80,
    color: "truecolor",
    palette: "",
    target: "fg",
    dither: "",
    invert: false,
  });
  const picture = useRef<Picture | null>(null);
  const [pictureName, setPictureName] = useState("the sample photo");
  const [generation, setGeneration] = useState(0);
  const [art, setArt] = useState("");
  const [took, setTook] = useState(0);
  const [error, setError] = useState("");
  const [copied, setCopied] = useState(false);
  const [dragging, setDragging] = useState(false);

  // Load the engine, then the sample photo.
  useEffect(() => {
    load(wasmUrl)
      .then(async () => {
        setMenus({ styles: styles(), palettes: palettes(), dithers: dithers() });
        const bytes = new Uint8Array(await (await fetch(SAMPLE)).arrayBuffer());
        open(bytes, "the sample photo");
        setReady(true);
      })
      .catch((e) => setError(`The demo could not start: ${errMsg(e)}`));
  }, []);

  function open(bytes: Uint8Array, name: string) {
    try {
      const next = Picture.decode(bytes);
      picture.current?.free();
      picture.current = next;
      setPictureName(name);
      setGeneration((g) => g + 1);
      setError("");
    } catch (e) {
      setError(errMsg(e));
    }
  }

  async function openFile(file: File | undefined) {
    if (file) open(new Uint8Array(await file.arrayBuffer()), file.name);
  }

  function render(format: Format): Uint8Array {
    const s = settings;
    const pic = picture.current;
    if (!pic) throw new Error("No picture is open.");
    // Plain text carries no colour: leave colour out and the core chooses
    // none, rather than refusing a request for both.
    const plain = format === "text";
    return pic.render(format, {
      style: s.style,
      columns: s.columns,
      color: plain ? undefined : s.color,
      palette: plain || !s.palette ? undefined : s.palette,
      target: s.target,
      dither: s.dither || undefined,
      invert: s.invert,
    });
  }

  // Re-render shortly after the controls settle, so dragging the width slider
  // does not queue a render per pixel.
  useEffect(() => {
    if (!picture.current) return;
    const timer = setTimeout(() => {
      try {
        const start = performance.now();
        const png = render("png");
        setTook(Math.round(performance.now() - start));
        const url = URL.createObjectURL(new Blob([png as BlobPart], { type: "image/png" }));
        setArt((old) => {
          if (old) URL.revokeObjectURL(old);
          return url;
        });
        setError("");
      } catch (e) {
        setError(errMsg(e));
      }
    }, 60);
    return () => clearTimeout(timer);
  }, [settings, generation]);

  async function copyText() {
    try {
      await navigator.clipboard.writeText(new TextDecoder().decode(render("text")));
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch (e) {
      setError(errMsg(e));
    }
  }

  function save(format: "png" | "html" | "svg") {
    try {
      const type = { png: "image/png", html: "text/html", svg: "image/svg+xml" }[format];
      download(render(format), type, `art.${format}`);
    } catch (e) {
      setError(errMsg(e));
    }
  }

  const set = <K extends keyof Settings>(key: K, value: Settings[K]) =>
    setSettings((s) => ({ ...s, [key]: value }));
  const style = menus?.styles.find((s) => s.name === settings.style);
  const usesTarget = ["ramp", "braille", "edges", "glyph"].includes(settings.style);

  return (
    <div
      class={`demo${dragging ? " demo-drop" : ""}`}
      onDragOver={(e) => {
        e.preventDefault();
        setDragging(true);
      }}
      onDragLeave={() => setDragging(false)}
      onDrop={(e) => {
        e.preventDefault();
        setDragging(false);
        openFile(e.dataTransfer?.files[0]);
      }}
    >
      <div class="demo-controls">
        <div class="demo-field">
          <span>Image</span>
          {/* The native file control is hidden behind a button: styled as a
              text field it is unreadable, and unstyled it does not match. */}
          <label class={`btn ghost demo-file${ready ? "" : " is-disabled"}`}>
            Choose an image…
            <input
              type="file"
              accept="image/png,image/jpeg,image/gif,image/webp,image/bmp,image/tiff"
              disabled={!ready}
              onChange={(e) => {
                const input = e.target as HTMLInputElement;
                openFile(input.files?.[0]);
                // Choosing the same file again should reload it.
                input.value = "";
              }}
            />
          </label>
          <small class="demo-file-name" title={pictureName}>{pictureName}</small>
        </div>
        <label class="demo-field">
          <span>Style</span>
          <select value={settings.style} disabled={!ready} onChange={(e) => set("style", (e.target as HTMLSelectElement).value as Style)}>
            {menus?.styles.map((s) => <option value={s.name}>{s.name}</option>)}
          </select>
        </label>
        <label class="demo-field">
          <span>Width: {settings.columns} columns</span>
          <input
            type="range"
            min={20}
            max={200}
            step={2}
            value={settings.columns}
            disabled={!ready}
            onInput={(e) => set("columns", Number((e.target as HTMLInputElement).value))}
          />
        </label>
        <label class="demo-field">
          <span>Colour</span>
          <select value={settings.color} disabled={!ready} onChange={(e) => set("color", (e.target as HTMLSelectElement).value as ColorDepth)}>
            {COLORS.map(([value, label]) => <option value={value}>{label}</option>)}
          </select>
        </label>
        <label class="demo-field">
          <span>Palette</span>
          <select value={settings.palette} disabled={!ready} onChange={(e) => set("palette", (e.target as HTMLSelectElement).value)}>
            <option value="">none</option>
            {menus?.palettes.map((p) => <option value={p.name}>{p.name}</option>)}
          </select>
        </label>
        <label class="demo-field">
          <span>Dither</span>
          <select value={settings.dither} disabled={!ready} onChange={(e) => set("dither", (e.target as HTMLSelectElement).value)}>
            <option value="">style's default</option>
            {menus?.dithers.map((name) => <option value={name}>{name}</option>)}
          </select>
        </label>
        {usesTarget && (
          <label class="demo-field">
            <span>Colour goes on</span>
            <select value={settings.target} disabled={!ready} onChange={(e) => set("target", (e.target as HTMLSelectElement).value as ColorTarget)}>
              {TARGETS.map(([value, label]) => <option value={value}>{label}</option>)}
            </select>
          </label>
        )}
      </div>

      <div class="demo-actions">
        <label class="demo-check">
          <input type="checkbox" checked={settings.invert} disabled={!ready} onChange={(e) => set("invert", (e.target as HTMLInputElement).checked)} />
          Invert
        </label>
        <button class="btn primary" disabled={!art} onClick={() => save("png")}>Save PNG</button>
        <button class="btn ghost" disabled={!art} onClick={() => save("html")}>Save HTML</button>
        <button class="btn ghost" disabled={!art} onClick={copyText}>{copied ? "Copied" : "Copy as text"}</button>
      </div>

      <div class="demo-out">
        {style && (
          <div class="demo-meta">
            <span><b>{style.name}</b> {style.description}</span>
            <span>in a terminal: {style.needs}</span>
            {art && <span>{took} ms</span>}
          </div>
        )}
        <div class="demo-art">
          {art ? (
            <img src={art} alt={`${pictureName} as ${settings.style} text art, ${settings.columns} columns wide`} />
          ) : (
            <span class="demo-wait">{error ? "" : "Loading the engine…"}</span>
          )}
        </div>
        {error && <div class="demo-result demo-err">{error}</div>}
      </div>

      <p class="demo-note">
        Choose an image or drop one here. It is converted in this tab by dotterel's own engine,
        compiled to WebAssembly, and never uploaded.
      </p>
    </div>
  );
}

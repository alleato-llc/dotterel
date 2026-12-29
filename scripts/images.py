#!/usr/bin/env python3
"""Generate the pictures in fixtures/images/. Standard library only.

They are drawn, not photographs, and chosen for what a decoder or a style can
get wrong: soft gradients, hard edges, flat colour, transparency, gray, a
palette, 16 bits per channel, and a side that divides into nothing evenly.
"""
import math
import struct
import zlib
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "fixtures/images"


def png(name, width, height, color_type, rows, depth=8, palette=None):
    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    parts = [chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, depth, color_type, 0, 0, 0))]
    if palette:
        parts.append(chunk(b"PLTE", palette))
    parts.append(chunk(b"IDAT", zlib.compress(b"".join(b"\0" + bytes(row) for row in rows), 9)))
    parts.append(chunk(b"IEND", b""))
    (OUT / name).write_bytes(b"\x89PNG\r\n\x1a\n" + b"".join(parts))


def scene(x, y, w, h):
    """A sun over hills: gradients, a disc, a ridge line."""
    u, v = x / w, y / h
    if math.hypot(u - 0.68, (v - 0.34) * h / w) < 0.15:
        return (255, int(226 - 90 * v), 96)
    ridge = 0.62 + 0.1 * math.sin(u * 9) + 0.04 * math.sin(u * 31)
    if v > ridge:
        t = (v - ridge) / (1 - ridge)
        return (int(28 + 30 * t), int(92 - 50 * t), int(74 + 20 * u))
    return (int(30 + 200 * v), int(40 + 90 * v + 30 * u), int(110 + 60 * (1 - v)))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    w, h = 157, 113
    pixels = [[scene(x, y, w, h) for x in range(w)] for y in range(h)]
    png("scene.png", w, h, 2, [[c for p in row for c in p] for row in pixels])
    png("scene-16bit.png", w, h, 2,
        [[b for p in row for c in p for b in (c, c)] for row in pixels], depth=16)
    png("gray.png", 96, 64, 0, [[(x * 255 // 95 + y) % 256 for x in range(96)] for y in range(64)])
    bars = [(255, 0, 0), (255, 255, 0), (0, 255, 0), (0, 255, 255), (0, 0, 255), (255, 0, 255)]
    png("bars.png", 120, 60, 2, [[c for x in range(120) for c in bars[x // 20]] for _ in range(60)])
    palette = bytes(c for bar in bars for c in bar)
    png("bars-palette.png", 120, 60, 3, [[x // 20 for x in range(120)] for _ in range(60)],
        palette=palette)
    # Colour fading out, and full colour under full transparency.
    png("fade.png", 80, 80, 6,
        [[c for x in range(80) for c in (255 - y * 3, 60 + y * 2, x * 3, min(x * 4, 255))]
         for y in range(80)])
    # Lines at every angle, for the edges style.
    png("rays.png", 128, 128, 0,
        [[255 if math.sin(math.atan2(y - 63.5, x - 63.5) * 12) > 0 else 0 for x in range(128)]
         for y in range(128)])


if __name__ == "__main__":
    main()

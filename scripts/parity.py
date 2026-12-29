#!/usr/bin/env python3
"""Checks that the Rust and Swift engines draw the same art.

Asks both for the same renders and compares what they write byte for byte:
first the fixed cases in fixtures/cases.txt, then every picture in
fixtures/images/ with options picked at random. Standard library only.

    scripts/parity.py                 the check (builds both engines)
    scripts/parity.py --count 5000    a longer one
    scripts/parity.py --write         rewrite fixtures/renders/ from the Rust
                                      engine, after a change meant to alter them
"""
import argparse
import random
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "fixtures"
RUST = ROOT / "rust/target/release/dotterel"
SWIFT = ROOT / ".build/release/dotterel-swift"

STYLES = ["ramp", "half", "quadrant", "sextant", "octant", "braille", "edges", "glyph"]
PALETTES = ["ansi16", "xterm256", "grayscale", "gameboy", "cga", "pico8"]
DITHERS = ["none", "floyd-steinberg", "atkinson", "bayer4", "bayer8"]
CHARS = [" .oO@", "@#. ", " ░▒▓█", "01", " abc"]
GLYPHS = [" oO", "/\\|-_", "ABCabc", " ▀▄█", " ⠁⠿⣿"]


def cases():
    """`name image options...` per line, tab-separated."""
    for line in (FIXTURES / "cases.txt").read_text().splitlines():
        if line and not line.startswith("#"):
            name, image, *options = line.split("\t")
            yield name, [f"images/{image}", *options]


def rust(arguments):
    result = subprocess.run(
        [RUST, *arguments], cwd=FIXTURES, capture_output=True, stdin=subprocess.DEVNULL)
    # Its message goes to stderr; what matters here is that both refuse.
    return result.stdout if result.returncode == 0 else b"error"


def swift(requests):
    result = subprocess.run(
        [SWIFT], cwd=FIXTURES, capture_output=True, check=True,
        input="".join("\t".join(r) + "\n" for r in requests).encode())
    answers = result.stdout.split(b"\0")[:-1]
    return [b"error" if a.startswith(b"error: ") else a for a in answers]


def pick(rng, images):
    style = rng.choice(STYLES)
    request = [f"images/{rng.choice(images)}", "--style", style,
               "--color", rng.choice(["none", "16", "256", "truecolor"]),
               "--color-target", rng.choice(["fg", "bg", "both"])]
    size = rng.random()
    if size < 0.7:
        request += ["--width", str(rng.randint(1, 60))]
    if size > 0.5:
        request += ["--height", str(rng.randint(1, 30))]
    if rng.random() < 0.3:
        request += ["--palette", rng.choice(PALETTES)]
    if rng.random() < 0.5:
        request += ["--dither", rng.choice(DITHERS)]
    if rng.random() < 0.3:
        request += ["--chars", rng.choice(GLYPHS if style == "glyph" else CHARS)]
    if rng.random() < 0.2:
        request += ["--invert"]
    if rng.random() < 0.2:
        request += ["--background", "#%06x" % rng.randrange(1 << 24)]
    # Now and then outside what is allowed, which both should refuse.
    for flag, low, high in [("--brightness", -1.05, 1.05), ("--contrast", 0, 4.2), ("--gamma", 0.05, 6),
                            ("--saturation", 0, 4.2), ("--cell-aspect", 0.08, 2), ("--edge-threshold", 0, 1.05)]:
        if rng.random() < 0.15:
            request += [f"{flag}", f"{rng.uniform(low, high):.3f}"]
    return request


def build():
    subprocess.run(["cargo", "build", "--release", "--quiet", "-p", "dotterel-cli"], cwd=ROOT / "rust", check=True)
    subprocess.run(["swift", "build", "-c", "release", "--quiet", "--product", "dotterel-swift"], cwd=ROOT, check=True)


def difference(a, b):
    lines = list(zip(a.split(b"\n"), b.split(b"\n")))
    differing = [i for i, (x, y) in enumerate(lines) if x != y]
    if not differing:
        return f"{len(a)} bytes against {len(b)}"
    i = differing[0]
    return f"{len(differing)} of {len(lines)} lines, first line {i + 1}:\n    rust  {lines[i][0][:160]}\n    swift {lines[i][1][:160]}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--count", type=int, default=1500, help="random renders to compare")
    parser.add_argument("--seed", type=int, default=random.randrange(1 << 30))
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--no-build", action="store_true")
    arguments = parser.parse_args()
    if not arguments.no_build:
        build()

    if arguments.write:
        for name, request in cases():
            (FIXTURES / "renders" / f"{name}.ans").write_bytes(rust(request))
        print("wrote fixtures/renders/; look at the difference before committing it")
        return 0

    rng = random.Random(arguments.seed)
    images = sorted(p.name for p in (FIXTURES / "images").iterdir())
    requests = [r for _, r in cases()] + [pick(rng, images) for _ in range(arguments.count)]
    with ThreadPoolExecutor() as pool:
        ours = pool.map(rust, requests)
        chunks = [requests[i::8] for i in range(8)]
        theirs = [None] * len(requests)
        for i, answers in enumerate(pool.map(swift, chunks)):
            theirs[i::8] = answers
        ours = list(ours)

    wrong = [(r, a, b) for r, a, b in zip(requests, ours, theirs) if a != b]
    for request, a, b in wrong[:8]:
        print("differs:", " ".join(request), "\n  ", difference(a, b))
    refused = sum(a == b"error" for a in ours)
    print(f"{len(requests)} renders (seed {arguments.seed}): {len(wrong)} differ; {refused} were refused by the Rust engine")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())

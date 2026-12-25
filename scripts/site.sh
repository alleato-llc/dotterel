#!/bin/sh
# Rebuild the landing page's pictures from one photo, with dotterel itself:
#
#   web/public/demo/photo.jpg      the demo's starting picture (800 px)
#   web/public/art/hero.png        the hero: octants in full colour
#   web/public/art/<style>.png     one per style, for the styles section
#   web/public/art/palette-*.png   the palette examples
#   web/public/screenshots/*.png   the desktop window, light and dark
#
#   scripts/site.sh <photo>
#
# Every picture on the page is real dotterel output: change a style or the
# renderer, run this again, and commit what it writes. Use a photo you may
# publish (the published one is the maintainer's own).
set -eu

[ $# -eq 1 ] || { echo "usage: scripts/site.sh <photo>" >&2; exit 2; }
photo=$1
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

(cd rust && cargo build --release --quiet -p dotterel-cli &&
  cargo build --release --quiet -p dotterel-gui --example shot)
dot=rust/target/release/dotterel
art=web/public/art
work=rust/target/site
shots=web/public/screenshots
mkdir -p "$art" "$shots" web/public/demo "$work/Pictures"

# Work from an 1200 px copy: the art never needs more, and it keeps the run quick.
sips -Z 1200 -s format jpeg "$photo" --out "$work/photo.jpg" >/dev/null
sips -Z 800 -s format jpeg -s formatOptions 80 "$photo" --out web/public/demo/photo.jpg >/dev/null
src=$work/photo.jpg

"$dot" "$src" -s octant -w 120 -c truecolor --font-size 24 -o "$art/hero.png" --force
for style in ramp half quadrant sextant octant braille edges glyph; do
  "$dot" "$src" -s "$style" -w 48 -c truecolor --font-size 20 -o "$art/$style.png" --force
done
for palette in pico8 ansi16 cga gameboy; do
  "$dot" "$src" -s quadrant -w 48 -p "$palette" -d floyd-steinberg --font-size 20 \
    -o "$art/palette-$palette.png" --force
done

# The desktop window, drawn headless by the `shot` example (see there). It
# runs from inside the work directory so the window names the file
# "photo.jpg", whatever it was called. The captures are at twice the
# window's size; 1620 wide is plenty for the page.
cp "$src" "$work/Pictures/photo.jpg"
shot=$root/rust/target/release/examples/shot
for appearance in light dark; do
  (cd "$work" && "$shot" Pictures/photo.jpg "$root/$shots/octant-$appearance.png" "$appearance" octant)
  (cd "$work" && "$shot" Pictures/photo.jpg "$root/$shots/palette-$appearance.png" "$appearance" quadrant pico8)
done
for f in "$shots"/*.png; do
  sips --resampleWidth 1620 "$f" >/dev/null
done

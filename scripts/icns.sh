#!/bin/sh
# Render the macOS app icon, rust/crates/dotterel-gui/packaging/AppIcon.icns,
# from the icon's one source, rust/crates/dotterel-gui/assets/icon.svg.
#
# The release bundles it into dotterel.app (rust/salpa.yaml, `icon:`). The
# window draws the SVG itself at run time; only the Finder and the Dock before
# launch need this file. Every size is drawn by the app's own renderer (the
# GUI's `icon` example). Run it after changing the SVG, and commit the .icns.
#
# macOS only: iconutil writes the .icns.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root/rust"

cargo build --quiet -p dotterel-gui --example icon
set_dir=target/AppIcon.iconset
rm -rf "$set_dir"
mkdir -p "$set_dir" crates/dotterel-gui/packaging
for size in 16 32 128 256 512; do
  target/debug/examples/icon "$set_dir/icon_${size}x${size}.png" "$size"
  target/debug/examples/icon "$set_dir/icon_${size}x${size}@2x.png" $((size * 2))
done
iconutil -c icns "$set_dir" -o crates/dotterel-gui/packaging/AppIcon.icns
echo "wrote rust/crates/dotterel-gui/packaging/AppIcon.icns"

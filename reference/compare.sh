#!/usr/bin/env bash
# Renders a component's shadcn reference page and its gallery page at 2x, and writes
# target/compare/<component>-<light|dark>.png: shadcn, runecn, then the difference x3, without the
# gallery's sidebar.
#
#   reference/compare.sh button
#
# Needs Chromium or Chrome; set CHROMIUM if it isn't on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
name=${1:?usage: reference/compare.sh <component>}
chromium=${CHROMIUM:-$(command -v chromium || command -v chromium-browser || command -v google-chrome || true)}
[ -x "$chromium" ] || { echo "Chromium not found: set CHROMIUM to its path" >&2; exit 1; }
out=$PWD/target/compare
mkdir -p "$out"
cargo build --quiet

# Without hinting, Chromium lays text out with fractional advances, as it does on macOS and as
# Rune does everywhere.
shot() {
  "$chromium" --headless --no-sandbox --hide-scrollbars --disable-lcd-text --font-render-hinting=none \
    --allow-file-access-from-files --virtual-time-budget=5000 "$@" 2>/dev/null
}

for mode in light dark; do
  shot --force-device-scale-factor=2 --window-size=880,720 \
    --screenshot="$out/shadcn-$mode.png" "file://$PWD/reference/$name.html#$mode"
  target/debug/gallery --scene "$name-$mode" --scale 2 --size 880x720 --settle --snap "$out/runecn-$mode.png" 2>/dev/null
  shot --window-size=1408,4320 --screenshot="$out/$name-$mode.png" "file://$PWD/reference/compare.html#$mode"
  echo "target/compare/$name-$mode.png"
done

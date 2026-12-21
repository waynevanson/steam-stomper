#!/usr/bin/env bash
# Render a scripted scene into PNG frames, GIFs, contact sheets, and exported
# fire-simulation textures so the visuals can be inspected without guessing.
#
# Usage: scripts/capture.sh [cold|kindling|building|even|choked] [output-dir]
set -euo pipefail

cd "$(dirname "$0")/.."

scenario="${1:-even}"
out="${2:-captures/$scenario}"

case "$scenario" in
  cold | kindling | building | even | choked) ;;
  *)
    echo "usage: $0 [cold|kindling|building|even|choked] [output-dir]" >&2
    exit 2
    ;;
esac

export CLEVELAND_STEAMER_CAPTURE="$out"
export CLEVELAND_STEAMER_CAPTURE_SCENARIO="$scenario"
export CLEVELAND_STEAMER_OFFLINE=1

# The devenv shell opens the debug fire tuning panel by default. Keep scripted
# captures clean unless the panel is explicitly requested.
if [ "${CLEVELAND_STEAMER_CAPTURE_DEV_UI:-0}" = "1" ]; then
  export CLEVELAND_STEAMER_DEV_UI=1
else
  export CLEVELAND_STEAMER_DEV_UI=0
fi

echo "Capturing '$scenario' visuals into $out"
cargo run --quiet -p cleveland-steamer

echo
echo "Wrote:"
echo "  $out/contact-sheet.png        full-screen sequence overview"
echo "  $out/firebox-contact-sheet.png firebox close-up sequence overview"
echo "  $out/animation.gif            full-screen animation"
echo "  $out/firebox.gif              firebox close-up animation"
echo "  $out/frames/                  full-resolution frames"
echo "  $out/textures/                exported fire simulation textures"

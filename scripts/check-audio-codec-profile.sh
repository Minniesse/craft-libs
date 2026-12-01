#!/usr/bin/env bash
# Check the resolved graph, including features of crates kept by the reduced profile.
set -euo pipefail

graph=$(cargo tree --locked -p craft-audio --no-default-features --features "${1:-symphonia-core}" \
  -e normal,build --prefix none -f '{p} {f}')
if grep -E '^(craft-audio v.*[ ,](aac-decode|ac3-decode)(,|$)|symphonia-codec-aac v)' <<<"$graph"; then
  echo "audio codec profile contains AAC or AC-3" >&2
  exit 1
fi
grep -q '^craft-audio v.*[ ,]decode-native-core\(,\|$\)' <<<"$graph"
grep -q '^symphonia-bundle-flac v' <<<"$graph"
grep -q '^symphonia-codec-vorbis v' <<<"$graph"
echo "audio codec profile: ok"

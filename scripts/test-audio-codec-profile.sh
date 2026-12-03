#!/usr/bin/env bash
# Ensure each excluded feature is rejected, and the facade keeps HEIF metadata without decode.
set -euo pipefail

if (( $# == 0 )); then set -- x86_64-unknown-linux-gnu wasm32-unknown-unknown; fi
for platform do
  bash scripts/check-audio-codec-profile.sh symphonia-core "$platform"
  for row in \
    craft-audio/{aac-decode,aac-encode,ac3-decode,ac3-encode,eac3-encode} \
    craft-video/{h264-decode,h264-encode,hevc-decode,hevc-encode,prores,dnx,apv-decode,apv-encode,mpeg2-decode,mpeg2-encode} \
    craft-heif/decode symphonia/aac; do
    if output=$(bash scripts/check-audio-codec-profile.sh "symphonia-core,$row" "$platform" 2>&1); then
      echo "FAIL: graph accepted $row on $platform" >&2
      exit 1
    fi
    case "$row" in
      symphonia/aac) expected='^symphonia-codec-aac v' ;;
      *) expected="^${row%/*} v.*[ ,]${row#*/}(,|\$)" ;;
    esac
    grep -qF 'reduced media profile contains an excluded codec' <<<"$output"
    grep -Eq "$expected" <<<"$output" || { printf '%s\n' "$output"; exit 1; }
    if [[ $row == craft-heif/decode ]]; then grep -q '^heic-rs v' <<<"$output"; fi
    echo "PASS: $platform rejected $row"
  done
  facade=$(cargo tree --locked -p craft --no-default-features --features audio-symphonia-core,heif-metadata \
    --target "$platform" -e normal,build --prefix none -f '{p} {f}')
  grep -Eq '^craft-heif v.*[ ,]metadata(,|$)' <<<"$facade"
  if grep -E '^(craft-heif v.*[ ,]decode(,|$)|heic-rs v)' <<<"$facade"; then
    echo "FAIL: HEIF metadata enables decode on $platform" >&2
    exit 1
  fi
  echo "PASS: $platform facade keeps HEIF metadata without decode"
done

#!/usr/bin/env bash
# Check the resolved normal and build dependencies of the reduced media profile.
set -euo pipefail

IFS=, read -ra features <<< "${1:-symphonia-core}"
for i in "${!features[@]}"; do
  [[ ${features[i]} == */* ]] || features[i]="craft-audio/${features[i]}"
done
target=()
if [[ -n ${2:-} ]]; then target=(--target "$2"); fi

tree() {
  cargo tree --locked "${target[@]}" -e normal,build --prefix none -f '{p} {f}' "$@"
}

check_excluded() {
  local audio='aac-decode|aac-encode|ac3-decode|ac3-encode|eac3-encode'
  local video='h264-decode|h264-encode|hevc-decode|hevc-encode|prores|dnx|apv-decode|apv-encode|mpeg2-decode|mpeg2-encode'
  if grep -E "^(craft-audio v.*[ ,]($audio)(,|\$)|craft-video v.*[ ,]($video)(,|\$)|craft-heif v.*[ ,]decode(,|\$)|symphonia-codec-aac v|heic-rs v)" <<<"$1"; then
    echo "reduced media profile contains an excluded codec" >&2
    return 1
  fi
}

graph=$(tree -p craft-audio -p craft-video -p craft-heif --no-default-features --features "$(IFS=,; echo "${features[*]}")")
check_excluded "$graph"
grep -q '^craft-audio v.*[ ,]decode-native-core\(,\|$\)' <<<"$graph"
grep -q '^symphonia-bundle-flac v' <<<"$graph"
grep -q '^symphonia-codec-vorbis v' <<<"$graph"

aaf=$(tree -p craft-aaf)
check_excluded "$aaf"
grep -q '^craft-audio v.*[ ,]decode-native-core\(,\|$\)' <<<"$aaf"
echo "media codec profile: ok (${2:-native})"

#!/bin/sh
# Remux the contributor-generated Dolby tones with FFmpeg 8.0.1.
set -eu
cd "$(dirname "$0")"
ffmpeg -i tone.ac3 -map_metadata -1 -fflags +bitexact -c:a copy tone-ac3.mka
ffmpeg -i tone.eac3 -map_metadata -1 -fflags +bitexact -c:a copy tone-eac3.mka
ffmpeg -i tone.ac3 -map_metadata -1 -fflags +bitexact -c:a copy tone-ac3.mov
ffmpeg -i tone.eac3 -map_metadata -1 -fflags +bitexact -c:a copy tone-eac3.mp4

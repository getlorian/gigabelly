#!/bin/sh
# Records the README artwork to docs/. Needs macOS, `npm run ui` in another terminal, ffmpeg and webp.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -r "${tmp:?}"' EXIT
swiftc -o "$tmp/record" tools/record-art.swift
mkdir -p docs

# scene, seconds to skip
tile() {
  "$tmp/record" "$1" 800 560 "$2" 1 "$tmp/$1-"
  cwebp -quiet -q 88 -resize 1000 0 "$tmp/$1-0000.png" -o "docs/$1.webp"
}
tile find 1.24 & tile choose 3.8 & tile undo 3.2 &
"$tmp/record" hero 1600 640 1 260 "$tmp/hero-" &
wait
ffmpeg -v error -i "$tmp/hero-%04d.png" -vf scale=1400:-1:flags=lanczos "$tmp/small-%04d.png"
ffmpeg -v error -i "$tmp/hero-%04d.png" -vf scale=160:64,format=gray -f rawvideo "$tmp/gray"
# The loop runs between the two most similar frames that are 4 to 8 seconds apart.
frames=$(python3 - "$tmp" <<'PY'
import sys
data, size = open(sys.argv[1] + '/gray', 'rb').read(), 160 * 64
f = [data[i:i + size] for i in range(0, len(data), size)]
# Compares positions and the change to the next frame, so that the motion also continues.
diff = lambda a, b: sum((x - y) ** 2 for x, y in zip(f[a][::3], f[b][::3]))
cost, a, b = min((diff(a, b) + diff(a + 1, b + 1), a, b) for a in range(0, len(f) - 101, 2) for b in range(a + 100, min(a + 200, len(f) - 1), 2))
print(*(f'{sys.argv[1]}/small-{i + 1:04d}.png' for i in range(a, b)))
print('loop', a, b, 'difference', cost, file=sys.stderr)
PY
)
# shellcheck disable=SC2086
img2webp -loop 0 -lossy -q 72 -m 4 -d 40 $frames -o docs/hero.webp >/dev/null
cwebp -quiet -q 90 "${frames%% *}" -o docs/hero-still.webp
ls -l docs

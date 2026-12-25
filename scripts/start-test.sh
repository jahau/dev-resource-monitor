#!/usr/bin/env bash
# Starts the application, checks that it opens a window and keeps running, and takes a picture of it.
# Usage, inside an X session: bash scripts/start-test.sh PROGRAM PICTURE
set -euo pipefail

"$1" &
app=$!
trap 'kill "$app" 2>/dev/null || true' EXIT

for _ in $(seq 30); do
    kill -0 "$app"
    if xwininfo -root -tree | grep -q '"Dev Resource Monitor"'; then
        found=yes
        break
    fi
    sleep 1
done
test "${found:-no}" = yes

# A few samples, so that the picture shows data.
sleep 12
kill -0 "$app"
xwd -root -silent | convert xwd:- "$2"
colours=$(identify -format '%k' "$2")
echo "$2 has $colours colours"
# An empty window has only a few.
test "$colours" -gt 50

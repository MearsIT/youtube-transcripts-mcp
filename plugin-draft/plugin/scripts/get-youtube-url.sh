#!/usr/bin/env bash
# Print the YouTube watch URL of the currently open video in the CDP-enabled
# YouTube web app. Exits 2 if the debug port is unreachable, 3 if no video
# is open.
set -u

PORT="${YT_CDP_PORT:-9222}"

targets=$(curl -sf --max-time 2 "http://127.0.0.1:$PORT/json") || {
  echo "error: CDP port $PORT unreachable — relaunch the web app with Super+Shift+Y" >&2
  exit 2
}

url=$(printf '%s' "$targets" | jq -r '.[] | select(.type=="page") | .url' \
      | grep -m1 -E 'youtube\.com/watch\?v=|youtu\.be/')

if [ -z "$url" ]; then
  echo "error: no YouTube video open in the web app" >&2
  exit 3
fi

printf '%s\n' "$url"

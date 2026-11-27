#!/usr/bin/env bash
# Failure notification for a named cause. Actionless and non-blocking.
set -u

CAUSE="${1:?usage: notify-failure.sh <port|no-video|timeout|vault|invalid_url|no_ytdlp|no_captions|fetch-timeout|io> [detail]}"
DETAIL="${2:-}"

case "$CAUSE" in
  port)
    title="😕 Can't reach the YouTube app"
    body="The web app isn't sharing its debug port. Close it and relaunch with Super+Shift+Y, then try again." ;;
  no-video)
    title="😕 No video found"
    body="I couldn't find a YouTube video open in the web app. Open a video first, then try again." ;;
  timeout)
    title="⌛ That took too long"
    body="The summary didn't finish in time${DETAIL:+ for $DETAIL}. Want to give it another go?" ;;
  vault)
    title="😕 Setup problem"
    body="${DETAIL:-Something is wrong with the vault configuration.}" ;;
  invalid_url)
    title="😕 Invalid YouTube URL"
    body="$DETAIL" ;;
  no_ytdlp)
    title="😕 yt-dlp not found"
    body="$DETAIL" ;;
  no_captions)
    title="😕 No captions found"
    body="$DETAIL" ;;
  fetch-timeout)
    title="⌛ Fetching captions timed out"
    body="$DETAIL" ;;
  io)
    title="😕 Could not fetch captions"
    body="$DETAIL" ;;
  *)
    title="😕 Something went wrong"
    body="${DETAIL:-Unknown error.}" ;;
esac

# Notification bodies can render markup.
body=$(printf '%s' "$body" | sed 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g')

notify-send -u normal -i dialog-error "$title" "$body"

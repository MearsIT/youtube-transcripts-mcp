#!/usr/bin/env bash
# Success notification with an "Open in Obsidian" action (KTD5).
# notify-send -A implies --wait, so the caller must run this detached.
set -u

NOTE_REL="${1:?usage: notify-completion.sh <vault-relative-note-path> <title>}"
TITLE="${2:?usage: notify-completion.sh <vault-relative-note-path> <title>}"

uri="obsidian://open?vault=METJM&file=$(jq -rn --arg f "$NOTE_REL" '$f|@uri')"

# Notification bodies can render markup.
TITLE=$(printf '%s' "$TITLE" | sed 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g')

action=$(notify-send -u normal -i video \
  -A "open=Open in Obsidian" \
  "📹 YouTube summary ready" \
  "Hey, I've done it — \"$TITLE\" is saved to your vault.")

[ "${action:-}" = "open" ] && exec xdg-open "$uri"
exit 0

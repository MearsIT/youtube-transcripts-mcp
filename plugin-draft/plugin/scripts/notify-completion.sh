#!/usr/bin/env bash
# Success notification with an Open action (KTD5).
# notify-send -A implies --wait, so the caller must run this detached.
set -u

uri="${1:?usage: notify-completion.sh <uri> <title>}"
TITLE="${2:?usage: notify-completion.sh <uri> <title>}"

if [[ $uri == file://* ]]; then
  label="Open note"
  location="your notes folder"
else
  label="Open in Obsidian"
  location="your vault"
fi

# Notification bodies can render markup.
TITLE=$(printf '%s' "$TITLE" | sed 's/&/\&amp;/g; s/</\&lt;/g; s/>/\&gt;/g')

action=$(notify-send -u normal -i video \
  -A "open=$label" \
  "📹 YouTube summary ready" \
  "Hey, I've done it — \"$TITLE\" is saved to $location.")

[ "${action:-}" = "open" ] && exec xdg-open "$uri"
exit 0

#!/usr/bin/env bash
# Translate a `claude -p --output-format stream-json` event stream on stdin
# into stage updates the bar widget and its panel render.
#
# Format: "<icon>\t<label>". Stages only ever move forward — a late
# tool_result must not drag the display back to an earlier step.
set -u

STATUS="${1:?usage: stream-to-stage.sh <status-file> [url]}"
URL="${2:-}"
rank=0

# Line 1: "<icon>\t<label>\t<rank>". Line 2: the video URL. The panel needs
# the rank to mark earlier steps done, and the URL to say what is running.
emit() { # <rank> <icon> <label>
  [ "$1" -le "$rank" ] && return 0
  rank="$1"
  printf '%s\t%s\t%s\n%s\n' "$2" "$3" "$1" "$URL" > "$STATUS.$$" \
    && mv -f "$STATUS.$$" "$STATUS"
}

# One jq pass over the stream; everything else is a cheap case match.
jq --unbuffered -r '
  if .type == "assistant" then
    (.message.content[]? | select(.type == "tool_use") | "tool\t" + .name)
  elif .type == "user" then
    (.message.content[]? | select(.type == "tool_result") | "result\t")
  elif .type == "result" then
    "done\t" + (.subtype // "")
  else empty end
' 2>/dev/null | while IFS=$'\t' read -r kind name; do
  case "$kind" in
    tool)
      case "$name" in
        *create-youtube-summary-note)     emit 3 "⬇️" "Processing video" ;;
        Task|Glob|Grep)                   : ;;
        Write)                            emit 7 "✍️" "Writing note" ;;
      esac ;;
    # Results walk the display forward: the first result back means the
    # MCP tool has finished, and Claude is composing the summary.
    result)
      if [ "$rank" -ge 3 ]; then emit 6 "🧠" "Summarising"
      fi ;;
    done)   [ "$name" = "success" ] && emit 8 "✅" "Done" || emit 8 "⚠️" "Failed" ;;
  esac
done

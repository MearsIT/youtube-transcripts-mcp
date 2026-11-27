#!/usr/bin/env bash
# Fetch captions, watch for the summary note, and report progress.
set -u

URL="${1:?usage: process-youtube-url.sh <youtube-url>}"
VAULT_ROOT="${YT_VAULT_ROOT:-$HOME/Documents/Obsidian/METJM}"
TRANSCRIPT_DIR="${YT_VAULT:-$VAULT_ROOT/Transcripts/yt}"
NOTES_DIR="${YT_NOTES_DIR:-$VAULT_ROOT/Reference}"
TIMEOUT="${YT_TIMEOUT:-600}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# Stage file the bar widget renders. Kept outside the plugin directory: the
# shell watches that tree and would reload the plugin on every update.
STATUS="${YT_STATUS:-$HOME/.cache/youtube-captions.status}"
DEBUG="${YT_DEBUG:-1}"
DEBUG_LOG="${YT_DEBUG_LOG:-$HOME/.cache/youtube-captions-debug.log}"

mkdir -p "$(dirname "$STATUS")"
stage() { # <icon> <label> <rank>
  printf '%s\t%s\t%s\n%s\n' "$1" "$2" "$3" "$URL" > "$STATUS.$$" \
    && mv -f "$STATUS.$$" "$STATUS"
}

debug() {
  [ "$DEBUG" = "1" ] || return 0
  printf '[%s] %s\n' "$(date '+%Y-%m-%d %H:%M:%S')" "$*" >> "$DEBUG_LOG"
}

if [ "$DEBUG" = "1" ]; then
  printf '\n=== New run: %s ===\n' "$(date '+%Y-%m-%d %H:%M:%S')" >> "$DEBUG_LOG"
  debug "URL: $URL"
  debug "TRANSCRIPT_DIR: $TRANSCRIPT_DIR"
  debug "NOTES_DIR: $NOTES_DIR"
fi

[ -d "$TRANSCRIPT_DIR" ] || { "$SCRIPT_DIR/notify-failure.sh" vault "Transcript directory not found: $TRANSCRIPT_DIR"; exit 4; }
[ -d "$NOTES_DIR" ] || { "$SCRIPT_DIR/notify-failure.sh" vault "Notes directory not found: $NOTES_DIR"; exit 4; }

# Serialize invocations (KTD1): acquired after the preflight checks above so
# a bad-config failure still fails fast without waiting in line, and before
# the first "stage" write below so no invocation touches the shared status
# file before it has been serialized against every other invocation.
LOCK="${YT_LOCK:-$HOME/.cache/youtube-captions.lock}"
mkdir -p "$(dirname "$LOCK")"
exec 200>"$LOCK" || { "$SCRIPT_DIR/notify-failure.sh" vault "Could not open lock file: $LOCK"; exit 4; }
flock 200 || { "$SCRIPT_DIR/notify-failure.sh" vault "Could not acquire lock: $LOCK"; exit 4; }
debug "Lock acquired"

stage "🔗" "Found video" 1

tmp=
last_tmp=
trap 'rm -f -- "${tmp:-$STATUS.$$}" "$STATUS" "$STATUS.$$"; if [[ -n "$last_tmp" ]]; then rm -f -- "$last_tmp"; fi' EXIT

stage "⬇️" "Fetching captions" 2
fetch_args=(fetch "$URL" --json)
if [[ "$TRANSCRIPT_DIR" != "$HOME/Documents/Obsidian/METJM/Transcripts/yt" ]]; then
  fetch_args+=(--out "$TRANSCRIPT_DIR")
fi
fetch_rc=0
fetch_json=$(yt-note "${fetch_args[@]}") || fetch_rc=$?
if jq -e 'type == "object" and .ok == false' <<< "$fetch_json" >/dev/null 2>&1; then
  cause=$(jq -r '.code' <<< "$fetch_json")
  detail=$(jq -r '.message' <<< "$fetch_json")
  case "$cause" in
    invalid_url|no_ytdlp|no_captions|io) ;;
    timeout) cause=fetch-timeout ;;
    *) cause=io ;;
  esac
  "$SCRIPT_DIR/notify-failure.sh" "$cause" "$detail"
  exit "${fetch_rc/#0/1}"
fi
if (( fetch_rc != 0 )) || ! jq -e '
  .ok == true and ([.title, .noteFilename, .transcriptPath] | all(type == "string" and length > 0))
' <<< "$fetch_json" >/dev/null 2>&1; then
  "$SCRIPT_DIR/notify-failure.sh" io "yt-note did not return a valid success response (exit $fetch_rc)."
  exit 1
fi
TITLE=$(jq -r '.title' <<< "$fetch_json")
NOTE_FILENAME=$(jq -r '.noteFilename' <<< "$fetch_json")
TRANSCRIPT_PATH=$(jq -r '.transcriptPath' <<< "$fetch_json")
stage "✅" "Captions ready" 3

tmp=$(mktemp) || { "$SCRIPT_DIR/notify-failure.sh" io "Could not create the watcher output file."; exit 1; }

# Watcher first (KTD4): close_write only fires after content is flushed, and
# starting before the launch means a fast completion cannot slip through.
# Recursive (-r): the note's folder is chosen by the tool's own topic-match
# guidance now, not fixed to NOTES_DIR's top level, so any Reference/<Topic>/
# subfolder must be watched too. %w%f yields the full path directly.
# Brace-grouped with 200>&- (KTD2): a trailing redirection on a pipeline only
# closes fd 200 for the last stage, which would leave inotifywait itself
# holding the lock open if it outlives this script.
{ inotifywait -q -r -e close_write --include '.*\.md$' -t "$TIMEOUT" \
              --format '%w%f' "$NOTES_DIR" > "$tmp"; } 200>&- &
watcher=$!

prompt=$(< "$SCRIPT_DIR/claude-prompt-template.txt")
prompt=${prompt//\{\{URL\}\}/"$URL"}
prompt=${prompt//\{\{NOTE_FILENAME\}\}/"$NOTE_FILENAME"}
prompt=${prompt//\{\{TRANSCRIPT_PATH\}\}/"$TRANSCRIPT_PATH"}
prompt=${prompt//\{\{TITLE\}\}/"$TITLE"}

stage "🤖" "Starting Claude" 4
claude_args=(-p --output-format stream-json --verbose
  --tools Read,Write --allowedTools Read,Write
  --add-dir "$NOTES_DIR" --add-dir "$VAULT_ROOT")
debug "Launching Claude"

# Brace-grouped with 200>&- (KTD2): closes fd 200 in the subshell every pipe
# stage forks from, so claude/tee/stream-to-stage.sh all lose the inherited
# fd together — an orphaned or slow-exiting claude process can no longer
# keep holding the lock after this script has otherwise finished a run.
if [ "$DEBUG" = "1" ]; then
  # Debug mode: capture full Claude output including tool responses
  { printf '%s' "$prompt" | claude "${claude_args[@]}" \
    2> >(tee -a "$DEBUG_LOG" >&2) \
    | tee -a "$DEBUG_LOG" \
    | "$SCRIPT_DIR/stream-to-stage.sh" "$STATUS" "$URL"; } 200>&- &
else
  # Normal mode: suppress stderr
  { printf '%s' "$prompt" | claude "${claude_args[@]}" \
    2>/dev/null | "$SCRIPT_DIR/stream-to-stage.sh" "$STATUS" "$URL"; } 200>&- &
fi
claude_pipe=$!

if ! wait "$watcher"; then
  debug "Watcher timeout - no note file appeared within $TIMEOUT seconds"
  kill "$claude_pipe" 2>/dev/null
  pkill -P "$claude_pipe" 2>/dev/null
  "$SCRIPT_DIR/notify-failure.sh" timeout "$URL"
  exit 1
fi

note=$(cat "$tmp")
[ -n "$note" ] || { debug "Empty note path from watcher"; "$SCRIPT_DIR/notify-failure.sh" timeout "$URL"; exit 1; }

debug "Note created: $note"
# Title contract (U5): the vault convention leaves the title unquoted unless
# it contains a colon, so strip optional surrounding quotes rather than
# splitting on them. Falls back to the filename.
title=$(sed -n 's/^title:[[:space:]]*//p' "$note" | head -1 | sed 's/^"//; s/"$//')
[ -n "$title" ] || title="$(basename "$note")"

# notify-completion.sh builds an Obsidian URI, which wants a vault-relative
# path. Fall back to the absolute path if it's outside VAULT_ROOT (note still
# opens correctly for anything under the vault; only the fallback case fails).
note_rel="${note#"$VAULT_ROOT"/}"

save_last() {
  local last="$HOME/.cache/youtube-captions.last" encoded timestamp path_field
  [[ "$note_rel" != /* ]] || return 1
  encoded=$(jq -rn --arg f "$note_rel" '$f|@uri') || return 1
  timestamp=$(date -u '+%Y-%m-%dT%H:%M:%SZ') || return 1
  mkdir -p -- "${last%/*}" || return 1
  last_tmp=$(mktemp "$last.XXXXXXXX") || return 1
  path_field=${note_rel//[$'\t\r\n']/ }
  printf '%s\t%s\t%s\t%s\n' "${title//[$'\t\r\n']/ }" "$path_field" \
    "obsidian://open?vault=METJM&file=$encoded" "$timestamp" > "$last_tmp" &&
    mv -f -- "$last_tmp" "$last"
}
save_last || printf 'Could not save the last summary link.\n' >&2

# Drain the final stage before removing the status file.
wait "$claude_pipe"
{ "$SCRIPT_DIR/notify-completion.sh" "$note_rel" "$title"; } 200>&- &
disown

printf '%s\n' "$note"

#!/usr/bin/env bash
# Fetch captions, watch for the summary note, and report progress.
set -u

URL="${1:?usage: process-youtube-url.sh <youtube-url>}"
TIMEOUT="${YT_TIMEOUT:-600}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=plugin-draft/plugin/scripts/config.sh
source "$SCRIPT_DIR/config.sh"

# Agent presets. The Codex preset is unverified.
claude_preset=(claude -p --output-format stream-json --verbose
  --tools Read,Write --allowedTools Read,Write
  --add-dir "$NOTES_DIR" --add-dir "$VAULT_ROOT")
codex_preset=(codex exec --sandbox workspace-write --skip-git-repo-check --cd "$VAULT_ROOT" -)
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
[[ $YT_AGENT_NAME == none || -d $NOTES_DIR ]] || { "$SCRIPT_DIR/notify-failure.sh" vault "Notes directory not found: $NOTES_DIR"; exit 4; }

# Serialize invocations (KTD1): acquired after the preflight checks above so
# a bad-config failure still fails fast without waiting in line, and before
# the first "stage" write below so no invocation touches the shared status
# file before it has been serialized against every other invocation.
LOCK="${YT_LOCK:-$HOME/.cache/youtube-captions.lock}"
mkdir -p "$(dirname "$LOCK")"
exec 200>"$LOCK" || { "$SCRIPT_DIR/notify-failure.sh" vault "Could not open lock file: $LOCK"; exit 4; }
flock 200 || { "$SCRIPT_DIR/notify-failure.sh" vault "Could not acquire lock: $LOCK"; exit 4; }
debug "Lock acquired"

if [[ $YT_AGENT_NAME == claude ]]; then stage "🔗" "Found video" 1; fi

tmp=
last_tmp=
trap 'rm -f -- "${tmp:-$STATUS.$$}" "$STATUS" "$STATUS.$$"; if [[ -n "$last_tmp" ]]; then rm -f -- "$last_tmp"; fi' EXIT

stage "⬇️" "Fetching captions" 2
fetch_args=(fetch "$URL" --json)
if [[ "$TRANSCRIPT_DIR" != "$DEFAULT_TRANSCRIPT_DIR" || -r "${XDG_CONFIG_HOME:-$HOME/.config}/yt-note/config.toml" ]]; then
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
case "$YT_AGENT_NAME" in
  claude) stage "✅" "Captions ready" 3 ;;
  none) stage "✅" "Done" 8; exit 0 ;;
esac

# Marker file: the note we wait for must be newer than this.
tmp=$(mktemp) || { "$SCRIPT_DIR/notify-failure.sh" io "Could not create the marker file."; exit 1; }

prompt=$(< "$SCRIPT_DIR/claude-prompt-template.txt")
prompt=${prompt//\{\{URL\}\}/"$URL"}
prompt=${prompt//\{\{NOTE_FILENAME\}\}/"$NOTE_FILENAME"}
prompt=${prompt//\{\{TRANSCRIPT_PATH\}\}/"$TRANSCRIPT_PATH"}
prompt=${prompt//\{\{TITLE\}\}/"$TITLE"}
prompt=${prompt//\{\{NOTES_DIR\}\}/"$NOTES_DIR"}
prompt=${prompt//\{\{NOTE_PATH\}\}/"$NOTES_DIR/$NOTE_FILENAME"}
prompt=${prompt//\{\{VAULT_ROOT\}\}/"$VAULT_ROOT"}
prompt=${prompt//\{\{MODE\}\}/"$YT_MODE"}

case "$YT_AGENT_NAME" in
  claude)
    stage "🤖" "Starting Claude" 4
    debug "Launching Claude"
    # Close the lock fd in every fork of the pipeline.
    if [ "$DEBUG" = "1" ]; then
      # Debug mode: capture full Claude output including tool responses
      { printf '%s' "$prompt" | timeout "$TIMEOUT" "${claude_preset[@]}" \
        2> >(tee -a "$DEBUG_LOG" >&2) \
        | tee -a "$DEBUG_LOG" \
        | "$SCRIPT_DIR/stream-to-stage.sh" "$STATUS" "$URL"; } 200>&- &
    else
      # Normal mode: suppress stderr
      { printf '%s' "$prompt" | timeout "$TIMEOUT" "${claude_preset[@]}" \
        2>/dev/null | "$SCRIPT_DIR/stream-to-stage.sh" "$STATUS" "$URL"; } 200>&- &
    fi
    wait "$!"
    ;;
  codex|custom)
    if [[ $YT_AGENT_NAME == custom && -z $YT_AGENT_CMD ]]; then
      "$SCRIPT_DIR/notify-failure.sh" io "The custom agent command is empty."
      exit 1
    fi
    stage "🧠" "Summarising" 6
    if [[ $YT_AGENT_NAME == codex ]]; then
      agent_cmd=("${codex_preset[@]}")
    else
      agent_cmd=(bash -c "$YT_AGENT_CMD")
    fi
    timeout "$TIMEOUT" "${agent_cmd[@]}" <<< "$prompt" 200>&- > /dev/null ||
      debug "$YT_AGENT_NAME exited with status $?"
    ;;
  *)
    "$SCRIPT_DIR/notify-failure.sh" io "Unknown summary agent: $YT_AGENT_NAME"
    exit 1
    ;;
esac

# Match only the required filename written after this run started.
note=$(find "$NOTES_DIR" -type f -name "$NOTE_FILENAME" -newer "$tmp" -print -quit 2>/dev/null)
if [ -z "$note" ]; then
  debug "No note named $NOTE_FILENAME appeared (timeout $TIMEOUT s or agent failed)"
  "$SCRIPT_DIR/notify-failure.sh" timeout "$URL"
  exit 1
fi

debug "Note created: $note"
# Title contract (U5): the vault convention leaves the title unquoted unless
# it contains a colon, so strip optional surrounding quotes rather than
# splitting on them. Falls back to the filename.
title=$(sed -n 's/^title:[[:space:]]*//p' "$note" | head -1 | sed 's/^"//; s/"$//')
[ -n "$title" ] || title="$(basename "$note")"

encode_uri() { jq -rn --arg value "$1" '$value | @uri'; }
case "$YT_MODE" in
  folder)
    note_path=$(cd -- "$(dirname -- "$note")" && printf '%s/%s' "${PWD%/}" "${note##*/}") || exit 1
    encoded=$(jq -rn --arg path "$note_path" '$path | split("/") | map(@uri) | join("/")') || exit 1
    uri="file://$encoded"
    ;;
  *)
    note_path=${note#"${VAULT_ROOT%/}"/}
    vault_encoded=$(encode_uri "$YT_VAULT_NAME") || exit 1
    file_encoded=$(encode_uri "$note_path") || exit 1
    uri="obsidian://open?vault=$vault_encoded&file=$file_encoded"
    ;;
esac

save_last() {
  local last="$HOME/.cache/youtube-captions.last" timestamp path_field
  [[ $YT_MODE == folder || $note_path != /* ]] || return 1
  timestamp=$(date -u '+%Y-%m-%dT%H:%M:%SZ') || return 1
  mkdir -p -- "${last%/*}" || return 1
  last_tmp=$(mktemp "$last.XXXXXXXX") || return 1
  path_field=${note_path//[$'\t\r\n']/ }
  printf '%s\t%s\t%s\t%s\n' "${title//[$'\t\r\n']/ }" "$path_field" \
    "$uri" "$timestamp" > "$last_tmp" &&
    mv -f -- "$last_tmp" "$last"
}
save_last || printf 'Could not save the last summary link.\n' >&2

if [[ $YT_AGENT_NAME != claude ]]; then stage "✅" "Done" 8; fi
{ "$SCRIPT_DIR/notify-completion.sh" "$uri" "$title"; } 200>&- &
disown

printf '%s\n' "$note"

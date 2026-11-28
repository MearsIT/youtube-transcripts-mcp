#!/usr/bin/env bash
set -euo pipefail

DRAFT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
work=$(mktemp -d "$DRAFT/.dry.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
unset YT_MODE YT_VAULT_NAME YT_AGENT_NAME YT_AGENT_CMD
export TMPDIR="$work" HOME="$work/home" XDG_CONFIG_HOME="$work/config"
export YT_VAULT_ROOT="$work/Test Vault" YT_STATUS="$work/status" YT_LOCK="$work/lock"
export YT_NOTES_DIR="$YT_VAULT_ROOT/Reference" YT_VAULT="$YT_VAULT_ROOT/Transcripts/yt"
export YT_DEBUG=0 YT_TIMEOUT=5
export DRY_NOTE='2026-11-27_1530-test.md' DRY_TITLE='Cats | dogs & birds'
export DRY_URL='https://www.youtube.com/watch?v=abcdefghijk&t=5'
export DRY_EXPECT_TRANSCRIPT_DIR="$YT_VAULT"
export DRY_TRANSCRIPT="$YT_VAULT/test transcript.txt"
export DRY_LOG="$work/stages" DRY_NOTICE="$work/notice" DRY_CLAUDE="$work/claude-called"
export DRY_MV
DRY_MV=$(command -v mv)
mkdir -p "$work/bin" "$HOME" "$YT_NOTES_DIR/Topic" "$YT_VAULT"

cat > "$work/bin/yt-note" <<'FAKE'
#!/usr/bin/env bash
set -eu
[[ $# == 5 && $1 == fetch && $2 == "$DRY_URL" && $3 == --json && $4 == --out && $5 == "$DRY_EXPECT_TRANSCRIPT_DIR" ]]
if [[ ${DRY_FAILURE:-0} == 1 ]]; then
  printf '%s\n' '{"ok":false,"code":"no_captions","message":"No English captions for dry run. <b>Try later</b>"}'
  exit 4
fi
printf 'Mock transcript\n' > "$DRY_TRANSCRIPT"
jq -n --arg title "$DRY_TITLE" --arg file "$DRY_NOTE" --arg path "$DRY_TRANSCRIPT" \
  '{ok:true,title:$title,noteFilename:$file,transcriptPath:$path}'
FAKE

cat > "$work/bin/claude" <<'FAKE'
#!/usr/bin/env bash
set -eu
: > "$DRY_CLAUDE"
[[ "$*" == "-p --output-format stream-json --verbose --tools Read,Write --allowedTools Read,Write --add-dir $YT_NOTES_DIR --add-dir $YT_VAULT_ROOT" ]]
prompt=$(cat)
[[ $prompt == *"$DRY_URL"* && $prompt == *"$DRY_TITLE"* && $prompt == *"$DRY_NOTE"* && $prompt == *"$DRY_TRANSCRIPT"* && $prompt != *'{{'* ]]
[[ -f $DRY_TRANSCRIPT ]]
printf '%s\n' \
  '{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Read"}]}}' \
  '{"type":"user","message":{"content":[{"type":"tool_result"}]}}' \
  '{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Write"}]}}' \
  '{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Read"}]}}' \
  '{"type":"user","message":{"content":[{"type":"tool_result"}]}}'
printf 'title: <b>Dry & ready</b>\tplain\n' > "$YT_NOTES_DIR/Topic/$DRY_NOTE"
printf '%s\n' '{"type":"result","subtype":"success"}'
FAKE

cat > "$work/bin/mv" <<'FAKE'
#!/usr/bin/env bash
set -eu
"$DRY_MV" "$@"
if [[ ${!#} == "$YT_STATUS" ]]; then
  IFS=$'\t' read -r icon label rank < "$YT_STATUS"
  printf '%s %s\n' "$rank" "$label" >> "$DRY_LOG"
fi
FAKE

cat > "$work/bin/notify-send" <<'FAKE'
#!/usr/bin/env bash
printf '%s\n' "$@" >> "$DRY_NOTICE"
FAKE

chmod +x "$work/bin/"*
export PATH="$work/bin:$PATH"
process="$DRAFT/plugin/scripts/process-youtube-url.sh"
note=$("$process" "$DRY_URL")
[[ "$note" == "$YT_NOTES_DIR/Topic/$DRY_NOTE" && -f $note && ! -e $YT_STATUS ]]
last="$HOME/.cache/youtube-captions.last"
last_record=$(< "$last")
expected_uri="obsidian://open?vault=METJM&file=Reference%2FTopic%2F$DRY_NOTE"
IFS=$'\t' read -r title rel uri stamp <<< "$last_record"
[[ $title == '<b>Dry & ready</b> plain' && $rel == "Reference/Topic/$DRY_NOTE" && $uri == "$expected_uri" ]]
[[ $stamp =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]]
printf '%s\t%s\t%s\t%s\n' "$title" "$rel" "$uri" "$stamp" | cmp -s - "$last"
[[ $(< "$DRY_NOTICE") == *'open=Open in Obsidian'*'&lt;b&gt;Dry &amp; ready&lt;/b&gt;'* ]]
printf 'PASS: last summary has four fields and survives exit; notification title is escaped\n'
expected='1 Found video
2 Fetching captions
3 Captions ready
4 Starting Claude
5 Reading transcript
6 Summarising
7 Writing note
8 Done'
actual=$(< "$DRY_LOG")
[[ "$actual" == "$expected" ]] || { printf 'Unexpected stage sequence:\n%s\n' "$actual" >&2; exit 1; }
printf '%s\n' "$actual"
printf 'PASS: no config defaults to Claude with the legacy arguments and stages\n'

rm -f -- "$DRY_CLAUDE"
: > "$DRY_LOG"
rc=0
DRY_FAILURE=1 "$process" "$DRY_URL" || rc=$?
[[ $rc == 4 && ! -e $DRY_CLAUDE && ! -e $YT_STATUS ]]
[[ $(< "$DRY_LOG") == $'1 Found video\n2 Fetching captions' ]]
[[ $(< "$last") == "$last_record" ]]
notice=$(< "$DRY_NOTICE")
[[ $notice == *'No captions found'* && $notice == *'No English captions for dry run. &lt;b&gt;Try later&lt;/b&gt;'* ]]
printf 'PASS: no_captions notified with CLI message, exited 4, and skipped Claude\n'

unset YT_VAULT_ROOT YT_VAULT YT_NOTES_DIR
mkdir -p "$XDG_CONFIG_HOME/yt-note" "$HOME/yt-note/transcripts"
config="$XDG_CONFIG_HOME/yt-note/config.toml"
export DRY_EXPECT_TRANSCRIPT_DIR="$HOME/yt-note/transcripts"
export DRY_TRANSCRIPT="$DRY_EXPECT_TRANSCRIPT_DIR/test transcript.txt"
cat > "$config" <<'TOML'
mode = "folder" # defaults to ~/yt-note
[agent]
name = "none"
TOML
: > "$DRY_LOG"
: > "$DRY_NOTICE"
[[ -z $("$process" "$DRY_URL") ]]
[[ -f $DRY_TRANSCRIPT && ! -e $HOME/yt-note/notes && ! -e $DRY_CLAUDE && ! -e $YT_STATUS ]]
[[ $(< "$DRY_LOG") == $'2 Fetching captions\n8 Done' ]]
[[ $(< "$last") == "$last_record" && ! -s $DRY_NOTICE ]]
printf 'PASS: folder mode with no agent saves only the transcript\n'

cat > "$work/bin/custom-summary" <<'FAKE'
#!/usr/bin/env bash
set -eu
[[ $# == 1 && $1 == 'test # argument' ]]
prompt=$(cat)
[[ $prompt == *"$DRY_TRANSCRIPT"* && $prompt == *"$NOTES_DIR"* && $prompt == *"$DRY_NOTE"* ]]
printf 'title: Custom summary\n' > "$NOTES_DIR/$DRY_NOTE"
FAKE
chmod +x "$work/bin/custom-summary"
export DRY_EXPECT_TRANSCRIPT_DIR="$work/My Notes/captions"
export DRY_TRANSCRIPT="$DRY_EXPECT_TRANSCRIPT_DIR/test transcript.txt"
mkdir -p "$DRY_EXPECT_TRANSCRIPT_DIR" "$work/My Notes/saved notes"
cat > "$config" <<TOML
mode = "folder"
notes_dir = "$work/My Notes"
transcripts_subdir = "captions"
summaries_subdir = "saved notes"
[agent]
name = "custom"
cmd = "custom-summary 'test # argument'" # shell command
TOML
: > "$DRY_LOG"
note=$("$process" "$DRY_URL")
[[ "$note" == "$work/My Notes/saved notes/$DRY_NOTE" && -f $note && ! -e $DRY_CLAUDE && ! -e $YT_STATUS ]]
IFS=$'\t' read -r title path uri stamp < "$last"
[[ $title == 'Custom summary' && $path == "$note" && $uri == "file://$work/My%20Notes/saved%20notes/$DRY_NOTE" ]]
[[ $(< "$DRY_LOG") == $'2 Fetching captions\n6 Summarising\n8 Done' ]]
[[ $(< "$DRY_NOTICE") == *'open=Open note'*'saved to your notes folder'* ]]
printf 'PASS: custom agent reads stdin and writes a summary with a file URI\n'

# The panel's location line and the rotating status words.
summary="$DRAFT/plugin/scripts/config-summary.sh"
[[ $("$summary") == *' · notes: saved notes' ]]
cat > "$config" <<TOML
mode = "obsidian"
notes_dir = "$work/Vault"
vault = "Foo Vault"
transcripts_subdir = "YouTube/Transcripts"
summaries_subdir = "YouTube/Notes"
TOML
[[ $("$summary") == 'Foo Vault · notes: YouTube/Notes' ]]
printf 'PASS: location line shows vault and notes folder, or the folder path\n'
if command -v node >/dev/null; then
  node -e '
    const s = require("fs").readFileSync(process.argv[1], "utf8").replace(".pragma library", "");
    const m = new Function(s + ";return {pools, pick, poolFor}")();
    for (const [name, list] of Object.entries(m.pools)) {
      if (list.length < 40 || new Set(list).size !== list.length) throw new Error(name + " pool too small or has duplicates");
      for (const w of list) if (!/^[A-Za-z'"'"' ,.-]+$/.test(w) || w.split(" ").length > 2) throw new Error("bad phrase: " + w);
    }
    for (const r of [1, 2, 3, 4, 5, 6, 7]) {
      const a = m.pick(r, ""), b = m.pick(r, a);
      if (!a || a === b) throw new Error("pick failed for rank " + r);
    }
    if (m.pick(8, "") !== "" || m.pick(0, "") !== "") throw new Error("ranks 0 and 8 must not rotate");
  ' "$DRAFT/plugin/words.js"
  printf 'PASS: status word pools have 40+ one or two word phrases, with no repeats in a row\n'
fi

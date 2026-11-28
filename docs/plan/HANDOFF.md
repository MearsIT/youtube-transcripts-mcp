# Handoff: yt-note (replace the YouTube MCP server)

Last updated: 2026-11-28. Branch `master` at `0f2deaf`, in sync with origin.

## Where we stopped
- Rust CLI `yt-note`, MCP wrapper `yt-note-mcp`, new plugin panel: all merged, pushed and INSTALLED.
- Open question (owner): does it work live? Three checks are still unverified (see Known gaps).
- Fragile state: none. No uncommitted work of mine. No servers or agents running.

## State by stream
| Stream | State |
|---|---|
| CLI (`rust/`) | complete. 35 tests, clippy clean (last run before merge). One live run ok. |
| Plugin rewire + panel | complete and installed. Bar test with the fixed script: unverified. |
| MCP wrapper for Claude Desktop | installed. Desktop restart and test: unverified. |
| Retire old Node MCP | not started. Needs owner go. |

## What is built (pointers)
- `docs/plan/cli-contract.md`: CLI contract and exit codes.
- `docs/plan/decisions.md`: decision register. `master-plan.md`: step log.
- `rust/src/lib.rs`, `ytdlp.rs`: fetch logic. `src/bin/yt-note-mcp.rs`: tools `fetch`, `save_note`. `src/bin/vault/mod.rs`: save rules.
- `plugin-draft/plugin/`: panel, bar widget, scripts. `plugin-draft/test-dry.sh`: dry test.
- `plugin-draft/plugin/scripts/process-youtube-url.sh`: flock, `yt-note fetch --json`, `claude -p`, `wait`, `find` note by exact filename, write `.last`.

## Machine-local state
- Installed: `~/.local/bin/yt-note`, `~/.local/bin/yt-note-mcp`.
- Plugin: `~/.config/omarchy/plugins/youtube-captions/`.
- Desktop config: `~/.config/Claude/claude_desktop_config.json` (only `youtube-transcripts` changed).
- Last summary record: `~/.cache/youtube-captions.last`.
- Backups: `~/.cache/youtube-captions-backup/`, `~/youtube-captions-backup.UuVYkpM1`, `~/.config/Claude/claude_desktop_config.json.bak.1795816098`.
- `yt-dlp` is the pacman package (`/usr/bin/yt-dlp`). Omarchy has no separate copy. Update it first if fetch fails.
- No secrets in the repo.

## Next work, in order
1. Owner: restart Claude Desktop, send a YouTube URL, confirm a note appears and the panel link updates.
2. Owner: press the bar button, confirm stages end, Stop goes away, link appears.
3. After a few days of use: retire the old Node server (needs owner go).
4. Optional: rewrite `README.md` (still the old Windows/Node text). Look at the Dependabot alert.

## Standing rules
- Push, install and live changes each need a new owner approval.
- Leave the owner's uncommitted files alone: `youtube-downloader.ts`, `build/youtube-downloader.*`, `.kilo/`, `concurrnet-tasks.md`.

## Agents and settings
- AGT-1: Hermes, `openai-codex:gpt-6.2-sol` (owner approved). Quota seen 2026-11-27: Codex 96%, Claude weekly 52%.
- Worker gotcha: worktrees see committed files only.

## Decisions already made
CLI-1 to CLI-4 and AGT-1 in `decisions.md`. CLI-4 (plugin rewire) is done. Wrapper with `fetch` and `save_note` tools: owner chose it.

## Gotchas and failed paths
- `cp` is aliased to `cp -i`. Use `command cp -f`.
- The `inotifywait` watcher missed notes (likely rename saves). Replaced by find-after-exit (commit 99128c3).
- Shell hot reload: `rescanPlugins` did not reload once. Touching the plugin files did.
- `/usr/bin/obsidian` is the app, not a CLI.
- Four stale worktrees and `t3/*` branches remain (merged). Remove only with owner go.

## Known gaps (recorded, not blocking)
- Unverified: real `claude -p` run with the fixed script; panel look; Desktop with `yt-note-mcp`.
- Unverified: `--tools Read,Write` may not block claude.ai connector tools.
- Note-format rules are duplicated in `rust/src/note_instructions.md` and the plugin template. They may drift.
- Vault name METJM is hardcoded.
- Dependabot alert on the repo (not read).

## First three things for the next orchestrator
1. Ask the owner what the Desktop and bar tests showed.
2. Fix what failed. Do not retry the watcher approach.
3. Offer the README rewrite and Node retirement.

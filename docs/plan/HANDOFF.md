# Handoff: yt-note (configurable setup)

Last updated: 2026-11-28. Branch `master`, pushed at `8aa81f8` (owner approved).

## Where we stopped
- Setup stream (S1, S2, S3) is merged on local `master`. The new build is INSTALLED on the owner's machine.
- The owner has not yet tested it live. Nothing in this handoff is verified live.
- Fragile state: none. No agents or servers running.

## State by stream
| Stream | State |
|---|---|
| CLI (`rust/`) | done. 43 tests, clippy clean. `yt-note setup` and `config.toml` added. |
| Plugin scripts | done. Agent runner (claude, codex, custom, none) and folder mode. 4 dry tests pass. |
| MCP wrapper | done. Reads the config. |
| README | rewritten for the new install flow. |
| Retire old Node MCP | not started. Needs owner go, after a few days of use. |

## What is built (pointers)
- `docs/plan/config-contract.md`: config file, resolution order, setup questions, agent rules.
- `docs/plan/decisions.md`: register (CLI-1..4, AGT-1, SET-1..5). `master-plan.md`: step log.
- `rust/src/config.rs`, `setup.rs`: config and setup. `rust/src/bin/vault/mod.rs`: save rules and links.
- `plugin-draft/plugin/scripts/config.sh`: bash config reader. `process-youtube-url.sh`: agent runner.
- Resolution order everywhere: env var (`YT_VAULT_ROOT`, `YT_VAULT`, `YT_NOTES_DIR`), then config, then old METJM defaults.

## Machine-local state
- Installed: `~/.local/bin/yt-note`, `yt-note-mcp` (current master build, with the `--show` fix). Previous binaries in `~/yt-note-backup.1UXhb8Kt`.
- Plugin: `~/.config/omarchy/plugins/youtube-captions/`. The dead vault scripts are gone (in the Trash and in the backups).
- Backup of the old install: `~/yt-note-backup.TcOhVDWq` (old binaries and plugin).
- Older backups: `~/.cache/youtube-captions-backup/`, `~/youtube-captions-backup.UuVYkpM1`, `~/.config/Claude/claude_desktop_config.json.bak.1795816098`.
- Config: `~/.config/yt-note/config.toml` (METJM vault, notes `YouTube/Notes`, transcripts `YouTube/Transcripts`, agent claude). The old `~/.config/youtube-captions/vault.json` is unused. The vault-chooser panel (other thread) is gone from the live plugin; copy in `~/yt-note-backup.TcOhVDWq/plugin`.
- No secrets in the repo.

## Next work, in order
0. Owner wants to change the status words later: edit `plugin-draft/plugin/words.js` (5 pools, 1-2 words each, dry test checks size and limits), then install and restart the shell.
1. Owner tests: bar button on a video; Claude Desktop restart and a URL; optionally `yt-note setup`.
2. (done) `yt-note` reinstalled with the `--show` fix.
3. (done) master pushed.
4. Later: retire the old Node server. Look at the Dependabot alert.

## Standing rules
- Push, install and live changes each need a new owner approval.
- Leave the owner's uncommitted files alone: `youtube-downloader.ts`, `build/youtube-downloader.*`, `.kilo/`, `concurrnet-tasks.md`.

## Agents and settings
- AGT-1: Hermes, `openai-codex:gpt-6.2-sol`. Both setup workers finished their 5 items.
- Worker gotchas: worktrees see committed files only. A worker resolved `Cargo.lock` offline and downgraded packages. Check the lock diff on every Rust merge.

## Gotchas and failed paths
- After every plugin install, restart the shell (`omarchy restart shell`, owner go first). `touch` and `rescanPlugins` did not reload the panel (2026-11-28). Do not use the `shell-hang` skill for this.
- `cp` is aliased to `cp -i`. Use `command cp -f`.
- Do not use an `inotifywait` watcher for the note. Find by exact filename after the agent exits.
- `cargo fmt --check` reports an old diff in `rust/src/clean.rs`. Not from this work.

## Known gaps (recorded, not blocking)
- Worktree `t3/configurable-vault-setup` (`~/.t3/worktrees/youtube-transcripts-mcp/t3-2d2cf742-abb4761a8b06d6da`) holds the owner's UNCOMMITTED vault-chooser panel work (13 files). Patch copy: `~/yt-note-backup.TcOhVDWq/vault-chooser-uncommitted.patch`. Do not remove. Ask the owner whether to port it onto `config.toml` or drop it.
- Dependabot: 1 open high alert, `zod` in the Node server (`package.json`, lock has 3.25.76; patched only in 4.6.6). Retiring the Node server resolves it. The owner has uncommitted edits to the Node files (`youtube-downloader.ts`, `build/`), so decide those first.
- Unverified live: bar run with the new scripts, panel with `file://` and non-METJM links, Desktop with the new binary, interactive `yt-note setup`.
- Codex preset is unverified. Non-claude agents show coarse stages only.
- The Rust CLI stores the agent choice but never launches an agent. The plugin does.
- Note-format rules are in `rust/src/note_instructions.md` and the plugin prompt template. They may drift.
- Claude `--tools Read,Write` may not block claude.ai connector tools.

## First three things for the next orchestrator
1. Ask the owner what the bar and Desktop tests showed. Fix what failed.
2. Offer the reinstall (for the `--show` fix) and the push.
3. Offer cleanup: stale worktrees, the two leftover plugin scripts, then Node retirement.

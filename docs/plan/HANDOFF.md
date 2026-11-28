# Handoff: yt-note (configurable setup)

Last updated: 2026-11-28. Everything is installed and the owner confirmed the live tests pass (panel, Claude Desktop, note location).

## Repos
- OLD working repo: `MearsIT/youtube-transcripts-mcp` (this folder, `origin`). Full history, plan docs, drafts. Archive.
- NEW clean repo: `MearsIT/yt-note` (private, branch `main`). Core only: plugin at the repo root (installable with `omarchy plugin add`), `rust/`, `tests/plugin-dry.sh`, README. Plugin id `io.github.mearsit.yt-note` (the installed local plugin is still `youtube-captions`). Published 2026-11-28 as `7ff051d` on top of the earlier `986446c`. Second commit `8aae9a6` made the defaults neutral (no METJM). Third commit `c84c649` simplified MCP `save_note`. The old repo and the installed copy still have the METJM fallback. A clean copy is built by hand; there is no sync. Port later changes by copying files (`plugin-draft/plugin/*` to the repo root, `rust/` to `rust/`, `plugin-draft/test-dry.sh` to `tests/plugin-dry.sh` with its path lines).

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
| Retire old Node MCP | done (2026-11-28, owner go). 48 Node files removed. `.mcp.json` now runs `yt-note-mcp`. |

## What is built (pointers)
- `docs/plan/config-contract.md`: config file, resolution order, setup questions, agent rules.
- `docs/plan/decisions.md`: register (CLI-1..4, AGT-1, SET-1..5). `master-plan.md`: step log.
- `rust/src/config.rs`, `setup.rs`: config and setup. `rust/src/bin/vault/mod.rs`: save rules and links.
- `plugin-draft/plugin/scripts/config.sh`: bash config reader. `process-youtube-url.sh`: agent runner.
- Resolution order everywhere: env var (`YT_VAULT_ROOT`, `YT_VAULT`, `YT_NOTES_DIR`), then config, then old METJM defaults.

## Machine-local state
- Installed from `MearsIT/yt-note` `c84c649`: `~/.local/bin/yt-note`, `yt-note-mcp` (new MCP, no folder arg). Backup of the previous binaries, old plugin, `shell.json` and `config.toml`: `~/yt-note-backup.YDBJhZes`.
- Plugin: `~/.config/omarchy/plugins/io.github.mearsit.yt-note/` (installed with `omarchy plugin add`, a git clone; update with `omarchy plugin update`). It replaced `youtube-captions` in the same bar slot (`shell.json`). The old `youtube-captions` folder is deleted (in the Trash and in the backup).
- Backup of the old install: `~/yt-note-backup.TcOhVDWq` (old binaries and plugin).
- Older backups: `~/.cache/youtube-captions-backup/`, `~/youtube-captions-backup.UuVYkpM1`, `~/.config/Claude/claude_desktop_config.json.bak.1795816098`.
- Config: `~/.config/yt-note/config.toml` (METJM vault, notes `YouTube/Notes`, transcripts `YouTube/Transcripts`, agent claude). The old `~/.config/youtube-captions/vault.json` is unused. The vault-chooser panel (other thread) is gone from the live plugin; copy in `~/yt-note-backup.TcOhVDWq/plugin`.
- No secrets in the repo.

## Next work, in order
1. Owner edits the status words: `plugin-draft/plugin/words.js`, then install + restart the shell (ask first).
2. Decide the vault-chooser worktree (`t3/configurable-vault-setup`, uncommitted panel UI). Terminal setup now covers vault discovery and subfolders. Porting the panel chooser is optional. Drop it when the owner says so (patch backup exists).
3. Verify live: interactive `yt-note setup` on a clean machine, Codex preset, Claude Desktop with `yt-note-mcp`.

## Standing rules
- Push, install and live changes each need a new owner approval.
- Leave the owner's uncommitted files alone: `youtube-downloader.ts`, `build/youtube-downloader.*`, `.kilo/`, `concurrnet-tasks.md`.

## Agents and settings
- AGT-1: Hermes, `openai-codex:gpt-6.2-sol`. Both setup workers finished their 5 items.
- Worker gotchas: worktrees see committed files only. Tests must set `XDG_CONFIG_HOME` (the owner's shell sets it to the real config). A worker resolved `Cargo.lock` offline and downgraded packages. Check the lock diff on every Rust merge.

## Gotchas and failed paths
- After every plugin install, restart the shell (`omarchy restart shell`, owner go first). `touch` and `rescanPlugins` did not reload the panel (2026-11-28). Do not use the `shell-hang` skill for this.
- `cp` is aliased to `cp -i`. Use `command cp -f`.
- Do not use an `inotifywait` watcher for the note. Find by exact filename after the agent exits.
- `cargo fmt --check` reports an old diff in `rust/src/clean.rs`. Not from this work.

## Known gaps (recorded, not blocking)
- (fixed in `MearsIT/yt-note` `c84c649`) MCP `save_note` has no folder argument now. The installed `yt-note-mcp` still comes from the old repo and keeps the old behaviour until it is rebuilt from `yt-note`.
- Worktree `t3/configurable-vault-setup` (`~/.t3/worktrees/youtube-transcripts-mcp/t3-2d2cf742-abb4761a8b06d6da`) holds the owner's UNCOMMITTED vault-chooser panel work (13 files). Patch copy: `~/yt-note-backup.TcOhVDWq/vault-chooser-uncommitted.patch`. Do not remove. Ask the owner whether to port it onto `config.toml` or drop it.
- Dependabot: the one `zod` alert (Node server) should close now the Node files are gone. Check on GitHub after the push.
- Unverified live: bar run with the new scripts, panel with `file://` and non-METJM links, Desktop with the new binary, interactive `yt-note setup`.
- Codex preset is unverified. Non-claude agents show coarse stages only.
- The Rust CLI stores the agent choice but never launches an agent. The plugin does.
- Note-format rules are in `rust/src/note_instructions.md` and the plugin prompt template. They may drift.
- Claude `--tools Read,Write` may not block claude.ai connector tools.

## First three things for the next orchestrator
1. Ask the owner what the bar and Desktop tests showed. Fix what failed.
2. Offer the reinstall (for the `--show` fix) and the push.
3. Offer cleanup: stale worktrees, the two leftover plugin scripts, then Node retirement.

# Handoff: yt-note

Last updated: 2026-11-28. The build is installed. The owner confirmed the live tests pass (panel, Claude Desktop, note location).

## Where we stopped
- Work is DONE and live. No open decision. No agents or servers run.
- The real project now lives in `MearsIT/yt-note` (`main`, `c84c649`). This repo is an ARCHIVE. Do new work in the clean repo.
- Nothing is unpushed here. Only `.kilo/` and `concurrnet-tasks.md` are untracked (owner files, leave them).

```
MearsIT/yt-note (main c84c649)   plugin at root + rust/ + tests/ + README   <- work here
        |  omarchy plugin add / update
        v
~/.config/omarchy/plugins/io.github.mearsit.yt-note   (installed, enabled)
~/.local/bin/yt-note, yt-note-mcp                      (built from c84c649)

MearsIT/youtube-transcripts-mcp (this repo, master 2b2a2aa)   archive: history + plan docs
```

## Repos
- NEW `MearsIT/yt-note` (private). Neutral defaults: no config means folder mode `~/yt-note`. Obsidian needs `yt-note setup`. MCP `save_note` has no folder argument.
- OLD (this folder). Still has the METJM fallback and the old `plugin-draft/` layout. Its README is stale. It does not sync with the new repo. Port by hand if ever needed.

## State by stream
| Stream | State |
|---|---|
| CLI (`rust/`) | done. 50 tests, clippy clean (last run on `c84c649`). |
| Plugin | done. Panel, location line, rotating words (`words.js`), agent runner. 8 dry checks. |
| MCP wrapper | done. Live-tested in Claude Desktop by the owner. |
| Setup (`yt-note setup`) | done. Vault discovery, subfolders, create/reuse, agent choice. |
| Node server retirement | done (813b75e). |
| Old plugin cleanup | done (CLN-4). |

## Machine-local state
- Config: `~/.config/yt-note/config.toml` (obsidian, METJM vault, `YouTube/Transcripts`, `YouTube/Notes`, agent claude).
- Backups: `~/yt-note-backup.YDBJhZes` (latest, holds old plugin), `~/yt-note-backup.TcOhVDWq` (holds `vault-chooser-uncommitted.patch`), `~/yt-note-backup.1UXhb8Kt`.
- Fragile: worktree `~/.t3/worktrees/youtube-transcripts-mcp/t3-2d2cf742-abb4761a8b06d6da` (branch `t3/configurable-vault-setup`) holds the owner's UNCOMMITTED vault-chooser panel work. Do not delete without the owner.
- No secrets in the repo.

## Next work
All optional. Wait for the owner.
1. Owner edits status words in `words.js` (in `yt-note`). Then push, `omarchy plugin update`, restart the shell (ask first).
2. Drop or port the vault-chooser worktree. The terminal setup replaced most of it.
3. Verify what is still unverified (below).

## Standing rules
- Push, install, delete and live changes each need new owner approval. Ask one decision per message.
- After every plugin install, restart the shell (`omarchy restart shell`, owner go first). Do not use `shell-hang` for this.
- No secrets in the repo. Leave `.kilo/` and `concurrnet-tasks.md` alone.

## Agents and settings
- AGT-1: Hermes workers, `openai-codex:gpt-6.2-sol`.
- Worker traps: worktrees see committed files only. Tests must set `XDG_CONFIG_HOME` (the owner's shell points it at the real config). Check `Cargo.lock` for downgrades after each Rust merge.

## Decisions already made
All in `docs/plan/decisions.md` (CLI-1..4, AGT-1, SET-1..6, PLG, CLN-1..4, REP-2, MCP-1, INS-2). Do not re-ask.

## Gotchas and failed paths
- `touch` and `rescanPlugins` do not reload the panel. Only a shell restart does.
- `cp` is aliased to `cp -i`. Use `command cp -f`.
- An install can overwrite a newer live-only plugin. Check the live folder before you copy (this happened once, PLG-2).
- Do not watch the vault with `inotifywait`. Find the note by exact filename after the agent exits.
- Do not run `cargo fmt` on the whole tree. It reformats unrelated files.

## Known gaps
- Unverified: interactive `yt-note setup` on a clean machine.
- Unverified: the Codex agent preset. Non-claude agents show coarse stages only.
- Unchecked: Dependabot `zod` alert on GitHub should be closed by the Node removal.
- Rust CLI stores the agent choice but never launches it. The plugin does.
- Note-format rules live in two places (`rust/src/note_instructions.md`, the plugin prompt). They may drift.
- Claude `--tools Read,Write` may not block claude.ai connector tools.

## First three things for the next orchestrator
1. Read this file, then work in `MearsIT/yt-note`, not here.
2. Ask the owner whether to drop the vault-chooser worktree.
3. Offer to check the Dependabot alert and to test `yt-note setup` in a temp `HOME`.

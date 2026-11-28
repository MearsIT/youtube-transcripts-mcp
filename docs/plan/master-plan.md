# Master plan

Goal: replace the MCP server with a Rust CLI `yt-note` that does the same work.
Contract: `cli-contract.md`.

Phase 1 (now): CLI build in `rust/`. Gate: `cargo test`, `cargo clippy -- -D warnings`, and a live run on one real video.
Phase 2 (later, needs go): rewire the plugin. Phase 3: retire the MCP server.

## Step log
- 2026-11-27: contract written. Phase 1 brief sent.
- 2026-11-27: CLI merged to master (merge commit, not pushed). 25 tests, clippy clean, live run ok.
- 2026-11-27: plugin draft merged to master under plugin-draft/ (not installed). Fixed fallback folder. Needs install approval.
- 2026-11-27: INSTALLED. yt-note -> ~/.local/bin; 5 plugin scripts replaced; old scripts in ~/.cache/youtube-captions-backup/. Live bar test pending (owner).
- 2026-11-27: panel redesign draft merged (plugin-draft/plugin/). Not installed. Needs install approval.
- 2026-11-27: panel INSTALLED. Backup ~/youtube-captions-backup.UuVYkpM1. Owner visual check pending.
- 2026-11-27: yt-note-mcp merged (35 tests). Not installed; Desktop config unchanged.
- 2026-11-27: yt-note-mcp INSTALLED; Desktop config youtube-transcripts entry now yt-note-mcp. Backup /home/jandal/.config/Claude/claude_desktop_config.json.bak.1795816098
- 2026-11-28: pushed master (0f2deaf). HANDOFF.md written.
- 2026-11-28: setup stream planned (SET-1..3 decided). config-contract.md written. No workers started.
- 2026-11-28: S2 merged (09b4f83, not pushed, not installed): configurable agent + folder mode in plugin scripts, 4 dry tests pass. Panel.qml link check widened by me. S1 still running. Codex preset unverified.
- 2026-11-28: S1 merged (9a3a6d0, not pushed, not installed): config.toml + `yt-note setup`. 42 tests, clippy clean. Cargo.lock restored to master + toml only (worker had downgraded libc etc offline). Rust does not launch agents: plugin does.
- 2026-11-28: S3 done: README.md rewritten for yt-note and setup (SET-5).
- 2026-11-28: INSTALLED S1+S2 build (backup ~/yt-note-backup.TcOhVDWq). Fixed `setup --show` with no config (43 tests, not yet installed). HANDOFF.md rewritten.
- 2026-11-28: SLIP: my install overwrote a newer live-only plugin (vault chooser, vault.json: notes=YouTube/Notes, transcripts=YouTube/Transcripts) built by another thread and never in the repo. Copy kept in ~/yt-note-backup.TcOhVDWq/plugin. Recovery decision PLG-2 open.
- 2026-11-28: PLG-2 done. Wrote ~/.config/yt-note/config.toml (METJM, YouTube/Notes, YouTube/Transcripts, claude). Prompt now saves at exact path. Plugin recopied to live (not pushed). Owner retest pending.
- 2026-11-28: PNL-1 built in repo (not installed): location line, rotating words (words.js, 5 pools x 45), config-summary.sh. 7 dry checks pass; qmllint clean. Look unverified until installed + shell restart.
- 2026-11-28: INSTALLED panel (location line + rotating words) and restarted shell. Owner confirmed: location line shows, words rotate. Backup ~/yt-note-backup.1UXhb8Kt. Owner will edit the words later (plugin-draft/plugin/words.js).
- 2026-11-28: PUSHED master to origin (0f2deaf..8aa81f8, 27 commits). Owner approved (NXT-1).
- 2026-11-28: cleanup (owner: "do all"): removed 4 merged worktrees+branches; trashed 2 dead plugin scripts; reinstalled yt-note (--show fix verified). Kept vault-chooser worktree (uncommitted work; patch backed up). Dependabot read: zod high, Node server. Node retirement NOT done (owner uncommitted edits).
- 2026-11-28: Node server RETIRED (CLN-3): 48 files removed, .mcp.json -> yt-note-mcp, README updated. Found + fixed test leak: tests read the real ~/.config/yt-note/config.toml (5 failures) -> isolated XDG_CONFIG_HOME. 43 tests pass, clippy clean. Not pushed.
- 2026-11-28: PUSHED 813b75e. S4 done: setup subfolders + create/reuse + confirm; 48 tests, clippy clean, hand-run ok in temp home. Owner delegated the finish ("go with your recommendations").
- 2026-11-28: Published the clean core to MearsIT/yt-note main (7ff051d, on top of 986446c; no force). 48 Rust tests + 7 dry checks pass from the clean tree; `omarchy plugin validate` ok.
- 2026-11-28: yt-note repo 2nd commit 8aae9a6: neutral defaults (no config = folder mode ~/yt-note; Obsidian needs setup). 50 Rust tests, 8 dry checks. Owner approved (REP-2). The old repo and the installed plugin still have the METJM defaults.
- 2026-11-28: yt-note repo commit c84c649: MCP-1 done. save_note has no folder argument; saves into the configured notes folder; no topic folders. 50 Rust tests, 8 dry checks. Owner chose A and said "go with your recommendations".
- 2026-11-28: INSTALLED yt-note c84c649 (binaries + plugin via omarchy plugin add; old youtube-captions disabled; bar slot kept). Backup /home/jandal/yt-note-backup.YDBJhZes. Owner restarts shell + Claude Desktop (INS-2).
- 2026-11-28: Owner confirmed the live tests pass (new plugin, MCP, note location). Old youtube-captions plugin folder deleted (CLN-4); backup stays.

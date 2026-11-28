# Decisions

| ID | Stream | Decision | Status | Date |
|----|--------|----------|--------|------|
| CLI-1 | CLI | Direction: Rust CLI replaces the MCP server (option C). | decided | 2026-11-27 |
| CLI-2 | CLI | Plugin (`~/.config/omarchy/plugins/youtube-captions`) stays unchanged for now. | decided | 2026-11-27 |
| CLI-3 | CLI | MCP server stays untouched until the CLI works end to end. | decided | 2026-11-27 |
| CLI-4 | Plugin | When and how to rewire the plugin to `yt-note fetch --json`. | parked | 2026-11-27 |
| AGT-1 | Agents | Use Hermes (provider acpRegistry_hermes) for all delegated workers from now on. Model: openai-codex:gpt-6.2-sol (orchestrator pick; Claude weekly quota was 52% left, Codex 96%). | decided | 2026-11-27 |
| SET-1 | Setup | Setup menu offers agents: claude, codex, custom command, none. | decided | 2026-11-28 |
| SET-2 | Setup | Setup first asks "Use Obsidian?". Yes (and Obsidian found): keep the existing vault process. No, or Obsidian not installed: plain folder, default ~/yt-note/, user may change it. | decided | 2026-11-28 |
| SET-3 | Setup | Setup runs as terminal command `yt-note setup`. Plugin and MCP only read the config. | decided | 2026-11-28 |
| SET-4 | Setup | Start S1 (config core) and S2 (agent plug) as two Hermes workers. | decided | 2026-11-28 |
| SET-5 | Setup | Do S3 (README rewrite) next, before install or push. | decided | 2026-11-28 |
| SET-6 | Setup | Install the new build on the owner machine. | decided | 2026-11-28 |
| SET-7 | Setup | Fix `--show`, write handoff, owner tests. | decided | 2026-11-28 |
| SET-8 | Setup | Test first. No reinstall (--show fix) and no push until the owner reports. | decided | 2026-11-28 |
| PLG-1 | Plugin | Completion popup stays for now (it hides behind an open panel; revisit as a notify option). | decided | 2026-11-28 |
| PLG-2 | Plugin | Recovery: keep the new plugin; config.toml from owner vault.json; note saved at exact path, no topic folders; vault chooser dropped (use `yt-note setup`). | decided | 2026-11-28 |
| CLN-1 | Cleanup | Leave the ArtCraft note in Reference/Technology/. No move. | decided | 2026-11-28 |
| PNL-1 | Panel | Rotating status words show in the panel header only. Plus a small save-location line under the title. | decided | 2026-11-28 |
| NXT-1 | Next | Push master. | decided | 2026-11-28 |
| CLN-2 | Cleanup | Keep the vault discovery idea: pick a vault from the list of Obsidian-registered vaults, then confirm subfolders. Terminal `yt-note setup` already lists vaults; subfolder questions and create-confirm are missing. Worktree kept until ported. | decided | 2026-11-28 |
| CLN-3 | Cleanup | Retire the Node server now (no test period). Remove Node files, drop the one-line `en-orig` edit (Rust already has it), `.mcp.json` runs yt-note-mcp. | decided | 2026-11-28 |
| S4 | Setup | Setup asks two subfolders (Obsidian default YouTube/Transcripts + YouTube/Notes), lists create/reuse, confirms, refuses symlinks. Owner: "finish up, go with your recommendations". | decided | 2026-11-28 |
| REP-2 | Repo | New repo uses neutral defaults (folder mode ~/yt-note); no METJM fallback. Owner will migrate notes to the new folder structure. | decided | 2026-11-28 |
| MCP-1 | MCP | save_note drops the folder argument and saves straight into the configured notes folder (clean repo only). | decided | 2026-11-28 |
| INS-2 | Install | Install the clean yt-note build: binaries, plugin replaces youtube-captions. | decided | 2026-11-28 |
| CLN-4 | Cleanup | Delete the old disabled youtube-captions plugin folder after the owner confirms the tests pass. Backup stays. | decided | 2026-11-28 |

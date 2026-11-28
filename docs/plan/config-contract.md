# Config contract (yt-note setup)

Status: draft for S1 and S2. Decisions: SET-1, SET-2, SET-3.

## File
`~/.config/yt-note/config.toml` (respect `XDG_CONFIG_HOME`).

```toml
mode      = "folder"            # "folder" | "obsidian"
notes_dir = "/home/u/yt-note"   # folder mode: root. obsidian mode: vault root.
vault     = "METJM"             # obsidian mode only: vault name for obsidian:// links

transcripts_subdir = "Transcripts/yt"   # under notes_dir (obsidian default)
summaries_subdir   = "Reference"        # under notes_dir (obsidian default)

[agent]
name = "claude"                 # "claude" | "codex" | "custom" | "none"
cmd  = ""                       # custom only. Reads the prompt on stdin.
```

Folder mode defaults: `notes_dir = ~/yt-note`, `transcripts_subdir = "transcripts"`, `summaries_subdir = "notes"`.

## Resolution order (every binary)
1. Environment variable (`YT_VAULT_ROOT`, `YT_VAULT`, `YT_NOTES_DIR`). Keeps old behaviour.
2. `config.toml`.
3. No file: use the current hard-coded values (your METJM layout). Nothing breaks before setup runs.

## `yt-note setup` (interactive, terminal)
1. "Use Obsidian?" (default yes if `obsidian` is found, else no).
   - yes: pick the vault (existing process), set `mode=obsidian`, `vault`, `notes_dir`.
   - no: ask the notes folder (default `~/yt-note`), set `mode=folder`. Create the folders.
2. "Summary agent": claude | codex | custom command | none.
3. Write the file. Print the path. Never overwrite without asking.
Also: `yt-note setup --show` prints the config. `--non-interactive` takes flags and fails if one is missing.

## Agent rules
- Agent receives the summary prompt on stdin. It must write one note into `summaries_subdir`.
- Preset commands live in one table in the code. Only `claude` is tested (SET-1 note: codex preset unverified until run).
- `claude` gives stream-json, so the bar shows fine stages. Other agents give coarse stages only (fetching, summarising, done).
- `none`: save the transcript only. No summary. Exit 0.
- Safeguards in `vault/mod.rs` stay: no write outside `notes_dir`.

## Obsidian links
Link is `obsidian://open?vault=<vault>` in obsidian mode. Folder mode writes a `file://` link into `~/.cache/youtube-captions.last`.

## Not in scope
Claude Desktop config, the Omarchy panel UI, retiring the Node server.

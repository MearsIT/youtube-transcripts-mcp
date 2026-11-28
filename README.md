# yt-note

Turn a YouTube video into a transcript and a summary note.

`yt-note` is a Rust command-line tool. It downloads the captions with `yt-dlp`, cleans them and saves them as text. A summary agent of your choice can then write a note. You choose where the notes go: an Obsidian vault or a plain folder.

```
YouTube URL
    |
    v
yt-note fetch  --> transcript (.txt) in your notes folder
    |
    v
summary agent  --> note (.md)   (claude | codex | custom | none)
```

## Parts

| Part | What it does | Required |
|------|--------------|----------|
| `yt-note` | CLI: `fetch` and `setup` | yes |
| `yt-note-mcp` | MCP server for Claude Desktop (`fetch_youtube_captions`, `save_note`) | no |
| `plugin-draft/plugin/` | Omarchy panel and bar button that run the whole flow | no |

## Requirements

- `yt-dlp` on `PATH`. Update it first if a fetch fails.
- Rust (stable) to build.
- A summary agent CLI, only if you want summaries (`claude` is the tested one).

## Install

    cd rust
    cargo build --release
    install -m 755 target/release/yt-note target/release/yt-note-mcp ~/.local/bin/

Make sure `~/.local/bin` is on your `PATH`.

## Setup

    yt-note setup

Setup asks three things.

1. **Use Obsidian?** Yes: pick your vault. No, or Obsidian is not installed: pick a notes folder. The default is `~/yt-note`.
2. **Summary agent:** `claude`, `codex`, a custom command, or `none` (save the transcript only).
3. **Confirm.** Setup never replaces an existing config without asking.

The config is `~/.config/yt-note/config.toml`.

    mode               = "folder"          # or "obsidian"
    notes_dir          = "/home/you/yt-note"
    transcripts_subdir = "transcripts"
    summaries_subdir   = "notes"

    [agent]
    name = "none"                           # claude | codex | custom | none
    cmd  = ""                               # custom only: reads the prompt on stdin

Check it with `yt-note setup --show`. For a script, use `--non-interactive` with `--mode`, `--notes-dir`, `--vault`, `--agent` and `--agent-cmd`.

Without a config file, the tool keeps its old defaults (Obsidian vault `METJM`, agent `claude`). The environment variables `YT_VAULT_ROOT`, `YT_VAULT` and `YT_NOTES_DIR` override the config.

## Use

    yt-note fetch "https://www.youtube.com/watch?v=..." [--json]

The transcript goes to the transcripts folder. See [rust/README.md](rust/README.md) for the JSON output and the exit codes.

## Claude Desktop (optional)

Add the MCP server to the Claude Desktop config. Use the full path to the binary.

```json
{"mcpServers":{"youtube-transcripts":{"command":"/home/you/.local/bin/yt-note-mcp"}}}
```

Restart Claude Desktop. Claude then fetches the captions and writes the note itself, so no summary agent is needed. `yt-dlp` must be on Claude Desktop's `PATH`.

## Omarchy plugin (optional)

The plugin adds a panel and a bar button. It runs `yt-note fetch`, then your summary agent. Install steps and options are in [plugin-draft/plugin/README.md](plugin-draft/plugin/README.md). Only the `claude` agent shows fine-grained progress stages. Other agents show three coarse stages.

## Test

    cd rust
    cargo test
    cargo clippy --all-targets -- -D warnings
    bash ../plugin-draft/test-dry.sh

Tests use a fake `yt-dlp` and make no network calls.

## Status

- The `codex` agent preset is unverified.
- The old Node MCP server (`index.ts`, `build/`) is still in the repository. It is replaced by `yt-note-mcp` and will be removed later.

## Plans

Design notes and decisions: [docs/plan/](docs/plan/).

## License

MIT

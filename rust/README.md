# yt-note

The `yt-note` CLI and `yt-note-mcp` server share the same Rust code for fetching YouTube captions with `yt-dlp`, cleaning them and saving the transcript.

## Requirements

- `yt-dlp` on `PATH`
- Rust (stable) to build

## Build

    cd rust
    cargo build --release

The binaries are `target/release/yt-note` and `target/release/yt-note-mcp`.

## Setup

Run `yt-note setup`. It asks, in order: use Obsidian (a numbered list of the vaults Obsidian already knows), the transcripts and notes subfolders (defaults `YouTube/Transcripts` and `YouTube/Notes`; folder mode `transcripts` and `notes`), and the summary agent. It then lists the folders it will create and the ones it will reuse, and asks before it creates anything. Pass `--transcripts-subdir` and `--summaries-subdir` in non-interactive mode. Setup refuses a symlinked subfolder.

Run `yt-note setup` to pick an Obsidian vault or a plain notes folder. Folder mode defaults to `~/yt-note` and creates `transcripts/` and `notes/`. Setup records your summary agent preference; `yt-note fetch` itself only saves transcripts.

    yt-note setup --non-interactive --mode folder --notes-dir "$HOME/yt-note" --agent none
    yt-note setup --show

For Obsidian mode, pass `--vault NAME` as well as the vault path in `--notes-dir`. For `--agent custom`, pass `--agent-cmd COMMAND`. Non-interactive setup refuses to replace an existing config; interactive setup asks first.

The config is `~/.config/yt-note/config.toml` (or `$XDG_CONFIG_HOME/yt-note/config.toml`). Both binaries use it. `YT_VAULT_ROOT`, `YT_VAULT`, and `YT_NOTES_DIR` override the root, transcript directory, and summary directory respectively. Summary saves must stay inside the root. Without setup or overrides, the METJM layout still applies.

## Usage

    yt-note fetch <url> [--out DIR] [--json]

- `--out`: base directory. Default: the configured transcript directory, or `~/Documents/Obsidian/METJM/Transcripts/yt` without setup or overrides.
- `--json`: print one JSON object to stdout. Logs always go to stderr.
- Without `--json`: print a short summary.

Each run makes a session directory `OUT/YYYY-MM-DD_HHMMSS_<title>` (UTC stamp).
It holds the `.vtt` file and the cleaned `<title>_<timestamp>.txt` file.

## JSON

Success:

    {
      "ok": true,
      "url": "...",
      "videoId": "...",
      "title": "...",
      "sessionDir": "/abs/path",
      "vttPath": "/abs/path",
      "transcriptPath": "/abs/path",
      "noteFilename": "2026-11-27_1530-some-title.md",
      "stats": { "lines": 0, "words": 0, "characters": 0 },
      "text": "full cleaned text"
    }

Failure:

    { "ok": false, "code": "invalid_url", "message": "..." }

| code          | exit |
|---------------|------|
| (success)     | 0    |
| `invalid_url` | 2    |
| `no_ytdlp`    | 3    |
| `no_captions` | 4    |
| `timeout`     | 5    |
| `io`          | 6    |

Timeouts: 30 s for metadata, 60 s for the caption download.

## Claude Desktop (MCP)

- `fetch_youtube_captions` (`url`): fetches captions and returns the title, required note filename, transcript path, stats, note format, and cleaned text.
- `save_note` (`filename`, `content`, optional `folder`): saves a Markdown note up to 1 MiB without overwriting an existing file. Use an existing folder one or two levels below `Reference/`, or omit the folder to use `Reference/YouTube/`. A missing topic folder also falls back to `Reference/YouTube/`. With a custom summary directory, use that in place of `Reference/`. In folder mode the fallback is the summary directory itself. Returns the saved path and link (an Obsidian URI or a `file://` URI) and updates `~/.cache/youtube-captions.last`.

Ensure `yt-dlp` is on Claude Desktop's `PATH`.

Example Claude Desktop configuration (assumes the binary is installed at the path shown):

```json
{"mcpServers":{"youtube-transcripts":{"command":"/home/jandal/.local/bin/yt-note-mcp"}}}
```

## Test

    cargo test
    cargo clippy --all-targets -- -D warnings

Integration tests use a fake `yt-dlp` script on `PATH`. They use no network.

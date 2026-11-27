# yt-note

The `yt-note` CLI and `yt-note-mcp` server share the same Rust code for fetching YouTube captions with `yt-dlp`, cleaning them and saving the transcript.

## Requirements

- `yt-dlp` on `PATH`
- Rust (stable) to build

## Build

    cd rust
    cargo build --release

The binaries are `target/release/yt-note` and `target/release/yt-note-mcp`.

## Usage

    yt-note fetch <url> [--out DIR] [--json]

- `--out`: base directory. Default: `~/Documents/Obsidian/METJM/Transcripts/yt`.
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
- `save_note` (`filename`, `content`, optional `folder`): saves a Markdown note up to 1 MiB without overwriting an existing file. Use an existing folder one or two levels below `Reference/`, or omit the folder to use `Reference/YouTube/`. A missing topic folder also falls back to `Reference/YouTube/`. Returns the saved path and Obsidian URI and updates `~/.cache/youtube-captions.last`.

The server uses `~/Documents/Obsidian/METJM` as its vault root. Set `YT_VAULT_ROOT` in the server environment to override it. Transcripts go in `Transcripts/yt` under that root. Ensure `yt-dlp` is on Claude Desktop's `PATH`.

Example Claude Desktop configuration (assumes the binary is installed at the path shown):

```json
{"mcpServers":{"youtube-transcripts":{"command":"/home/jandal/.local/bin/yt-note-mcp"}}}
```

## Test

    cargo test
    cargo clippy --all-targets -- -D warnings

Integration tests use a fake `yt-dlp` script on `PATH`. They use no network.

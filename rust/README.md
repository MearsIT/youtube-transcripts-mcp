# yt-note

A small Rust CLI. It fetches YouTube captions with `yt-dlp`, cleans them and saves the text.
It replaces the TypeScript MCP server for this job.

## Requirements

- `yt-dlp` on `PATH`
- Rust (stable) to build

## Build

    cd rust
    cargo build --release

The binary is `target/release/yt-note`.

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

## Test

    cargo test
    cargo clippy --all-targets -- -D warnings

Integration tests use a fake `yt-dlp` script on `PATH`. They use no network.

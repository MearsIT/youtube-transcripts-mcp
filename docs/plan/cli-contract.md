# yt-note CLI contract (v1)

Binary: `yt-note`. Crate dir: `rust/`. Rust only calls `yt-dlp` as a child process.

## Command

    yt-note fetch <url> [--out DIR] [--json]

- `--out` default: `~/Documents/Obsidian/METJM/Transcripts/yt` (same as the MCP server).
- Without `--json`: print a short human summary to stdout.
- With `--json`: print ONE JSON object to stdout. All logs go to stderr.
- Never build a shell string. Pass yt-dlp arguments as a list.
- URL check: same rule as `isValidYouTubeUrl` in `youtube-downloader.ts`, but anchor the end
  of the video id (reject trailing junk). Reject before running yt-dlp.

## Steps (same as `create-youtube-summary-note`)

1. Fetch title and id: `yt-dlp --print %(title)s --print %(id)s URL` (30 s timeout).
2. Make session dir `OUT/YYYY-MM-DD_HHMMSS_<sanitized-title>` (ISO-style stamp, same as TS `createSessionId`).
3. Download captions: `--write-auto-sub --sub-lang en,en-orig --skip-download --no-cache-dir --ignore-errors --extractor-retries 3` (60 s timeout). Same user agent string as the TS code.
4. Find the `.en-orig.vtt` or `.en.vtt` file for the id. Fallback: any `.vtt`.
5. Clean the VTT. Same rules as `caption-cleaner.ts` (see tests).
6. Save cleaned text to `<session>/<title>_<timestamp>.txt`.
7. Build the note filename `YYYY-MM-DD_HHMM-kebab-title.md` (local time, kebab max 60 chars, fallback `video`).

## JSON output (success)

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

## JSON output (failure)

    { "ok": false, "code": "invalid_url|no_ytdlp|no_captions|timeout|io", "message": "..." }

Exit codes: 0 ok, 2 invalid_url, 3 no_ytdlp, 4 no_captions, 5 timeout, 6 io.
On failure with `--json`, print the failure object to stdout and use the exit code.

## Out of scope (v1)

No MCP server. No note writing. No vault reads. No plugin changes. No new dependencies beyond
`serde`, `serde_json`, `clap`, `chrono`, `regex`, `anyhow` (say so in the report if you add any other).

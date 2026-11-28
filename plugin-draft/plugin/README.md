# YouTube Captions panel draft

## Install (owner only)

Stop any active summary run. From the repository root, back up the live plugin outside the watched plugins directory, copy the draft over it, then rescan:

```bash
live="$HOME/.config/omarchy/plugins/youtube-captions"
backup=$(mktemp -d "$HOME/youtube-captions-backup.XXXXXXXX") &&
  cp -a -- "$live" "$backup/" &&
  cp -a -- plugin-draft/plugin/. "$live/" &&
  omarchy-shell shell rescanPlugins
```

Then restart the shell (`omarchy restart shell`). A rescan or `touch` does not reload an open panel.

## Configuration

Run `yt-note setup` to write `~/.config/yt-note/config.toml` (or `$XDG_CONFIG_HOME/yt-note/config.toml`). Without a config, the plugin uses Claude and the existing `METJM` layout. The `YT_VAULT_ROOT`, `YT_VAULT` (transcript directory), and `YT_NOTES_DIR` (summary directory) environment overrides still take precedence.

Set `mode` to `obsidian` for links to the configured vault, or `folder` for file links. Folder mode defaults to `~/yt-note` with `transcripts/` and `notes/` subdirectories. Choose `claude`, `codex` (preset unverified), `custom`, or `none` under `[agent]`. A custom `cmd` runs as a shell command, reads the prompt on stdin, and must write the requested note in the summaries directory. Use `none` to save only the transcript.

## Changes

- A small muted line under the panel title shows the vault (or notes folder) and where notes are saved. `scripts/config-summary.sh` prints it from `config.toml`.
- While a run is active, the header shows a pulsing one or two word phrase that changes every few seconds (for example "Percolating…"). Phrases live in `words.js`, 45 per stage group. The step list below stays literal.
- Monitor-style spacing, section headers, dividers and buttons using Omarchy's shared controls. The progress list still tracks the active stage.
- Type or paste a YouTube URL and select **Summarise**. Leave the field empty to use the current YouTube web app video.
- **Last summary** shows the newest note title and lets you open it in Obsidian or copy its URI. The cache record at `~/.cache/youtube-captions.last` survives shell restarts and unsuccessful runs. The completion notification still has its Open action.
- The panel ships an English translation catalog and renders note titles and video URLs as plain text.

After installing, check the layout against `corico.monitor`, keyboard focus and paste, the blank-field fallback, progress and Stop, and both last-summary buttons before and after reopening the panel or restarting the shell.

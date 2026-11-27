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

The pipeline uses the existing `yt-note` and Claude CLI setup. The Obsidian link targets the `METJM` vault.

## Changes

- Monitor-style spacing, section headers, dividers and buttons using Omarchy's shared controls. The progress list still tracks the active stage.
- Type or paste a YouTube URL and select **Summarise**. Leave the field empty to use the current YouTube web app video.
- **Last summary** shows the newest note title and lets you open it in Obsidian or copy its URI. The cache record at `~/.cache/youtube-captions.last` survives shell restarts and unsuccessful runs. The completion notification still has its Open action.
- The panel ships an English translation catalog and renders note titles and video URLs as plain text.

After installing, check the layout against `corico.monitor`, keyboard focus and paste, the blank-field fallback, progress and Stop, and both last-summary buttons before and after reopening the panel or restarting the shell.

# YouTube captions plugin draft

The plugin fetches and cleans captions with `yt-note`, then gives Claude the
local transcript path and required note filename. Claude uses Read and Write
instead of the YouTube transcripts MCP tool. The existing vault watcher,
status file, lock and notifications remain in use. No QML changes are needed
for the script swap.

## Install (owner only)

1. Put the built `yt-note` binary on the Omarchy session's `PATH` and verify it
   can be found with `command -v yt-note`. The CLI still needs `yt-dlp` on that
   `PATH`.
2. Wait for any active plugin run to finish. Back up the five live scripts to
   a separate directory, preserving executable permissions. The live
   directory is `~/.config/omarchy/plugins/youtube-captions/scripts/`.
3. From `plugin-draft/`, copy the five draft scripts over the live ones with
   `cp -p scripts/* "$HOME/.config/omarchy/plugins/youtube-captions/scripts/"`.

To roll back, wait for the current run to finish and copy the five backed-up
files back over the live scripts, preserving their permissions. The old
scripts will need their original MCP setup again.

## Dry run

Run `./test-dry.sh` from this directory. It uses a temporary vault, fake
`yt-note`, fake Claude and fake desktop notifications. It makes no network
requests and leaves the live installation alone.

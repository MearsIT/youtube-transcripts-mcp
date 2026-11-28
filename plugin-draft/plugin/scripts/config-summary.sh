#!/usr/bin/env bash
# Print one short line for the panel: where the notes are saved.
set -u
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$SCRIPT_DIR/config.sh"

root=${VAULT_ROOT%/}
notes=${NOTES_DIR%/}
rel=${notes#"$root"/}
[[ $notes == "$root"/* ]] || rel=${notes/#"$HOME"/\~}

if [[ $YT_MODE == folder ]]; then
  where=${root/#"$HOME"/\~}
else
  where=$YT_VAULT_NAME
fi
# Keep the output on one plain line.
printf '%s · notes: %s\n' "${where//[[:cntrl:]]/ }" "${rel//[[:cntrl:]]/ }"

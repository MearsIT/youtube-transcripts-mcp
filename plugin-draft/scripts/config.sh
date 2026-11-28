#!/usr/bin/env bash
# Read the quoted strings written by yt-note setup, without sourcing TOML.
yt_load_config() {
  local config="${XDG_CONFIG_HOME:-$HOME/.config}/yt-note/config.toml"
  local line section=top key value
  local heading='^[[:space:]]*\[([^]]+)\][[:space:]]*(#.*)?$'
  local assignment='^[[:space:]]*([a-z_]+)[[:space:]]*=[[:space:]]*"(([^"\]|\.)*)"[[:space:]]*(#.*)?$'
  local mode='' root='' vault='' transcripts='' summaries='' agent='' cmd=''

  if [[ -r $config ]]; then
    while IFS= read -r line || [[ -n $line ]]; do
      if [[ $line =~ $heading ]]; then
        section=${BASH_REMATCH[1]}
      elif [[ $line =~ $assignment ]]; then
        key=${BASH_REMATCH[1]} value=${BASH_REMATCH[2]}
        value=${value//\\\"/\"}
        value=${value//\\\\/\\}
        case "$section.$key" in
          top.mode) mode=$value ;;
          top.notes_dir) root=$value ;;
          top.vault) vault=$value ;;
          top.transcripts_subdir) transcripts=$value ;;
          top.summaries_subdir) summaries=$value ;;
          agent.name) agent=$value ;;
          agent.cmd) cmd=$value ;;
        esac
      fi
    done < "$config"
  fi

  DEFAULT_TRANSCRIPT_DIR="$HOME/Documents/Obsidian/METJM/Transcripts/yt"
  export YT_MODE="${YT_MODE:-${mode:-obsidian}}"
  if [[ $YT_MODE == folder ]]; then
    root=${root:-$HOME/yt-note}
    transcripts=${transcripts:-transcripts}
    summaries=${summaries:-notes}
  else
    root=${root:-$HOME/Documents/Obsidian/METJM}
    transcripts=${transcripts:-Transcripts/yt}
    summaries=${summaries:-Reference}
  fi
  export VAULT_ROOT="${YT_VAULT_ROOT:-$root}"
  export TRANSCRIPT_DIR="${YT_VAULT:-${VAULT_ROOT%/}/$transcripts}"
  export NOTES_DIR="${YT_NOTES_DIR:-${VAULT_ROOT%/}/$summaries}"
  export YT_VAULT_NAME="${YT_VAULT_NAME:-${vault:-METJM}}"
  export YT_AGENT_NAME="${YT_AGENT_NAME:-${agent:-claude}}"
  export YT_AGENT_CMD="${YT_AGENT_CMD:-$cmd}"
}
yt_load_config

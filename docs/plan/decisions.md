# Decisions

| ID | Stream | Decision | Status | Date |
|----|--------|----------|--------|------|
| CLI-1 | CLI | Direction: Rust CLI replaces the MCP server (option C). | decided | 2026-11-27 |
| CLI-2 | CLI | Plugin (`~/.config/omarchy/plugins/youtube-captions`) stays unchanged for now. | decided | 2026-11-27 |
| CLI-3 | CLI | MCP server stays untouched until the CLI works end to end. | decided | 2026-11-27 |
| CLI-4 | Plugin | When and how to rewire the plugin to `yt-note fetch --json`. | parked | 2026-11-27 |
| AGT-1 | Agents | Use Hermes (provider acpRegistry_hermes) for all delegated workers from now on. Model: openai-codex:gpt-6.2-sol (orchestrator pick; Claude weekly quota was 52% left, Codex 96%). | decided | 2026-11-27 |

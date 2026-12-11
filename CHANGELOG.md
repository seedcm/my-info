# Changelog

All notable changes to this project are documented here.

## Unreleased

New capabilities:

- **App inspector** (`W` / `app`): Linux/Windows process metadata, CPU/memory, command lines,
  Hyprland/X11 or Windows windows, target filters (`--pid`, `--process`, `--window`,
  `--application`) and a dashboard panel.
- **Live lock**: `--lock`, `-lockN` and `-kN` pin the focused view and refresh every N seconds;
  works with any information command and composes with items, targets, filters and levels.
- **Sub-items** for every section, with Chinese/English aliases and field/table/column/row
  focus; row filters also apply to JSON and the API. `--item`/bare names/qualified names.
- **Bilingual labels** (`--lang auto|en|zh|both`, `MI_LANG`) and bilingual help/combination
  help; trailing `?` or `--help` after a composed command.
- **Diagnostics**: `mi problem -d` adds inspection commands; `mi explain <code|item|command>`
  prints cause, commands and current instances; the dashboard shows an inspect hint.
- **Update helper**: `scripts/update.sh` for online GitHub/Gitee and local/offline source trees,
  plus detailed install/uninstall/update documentation.

Quality pass found and fixed:

- Correct per-interface IPv4 ownership when several interfaces share a subnet (uses fixed
  `ip -o -4 addr`, with the old fib_trie mapping as fallback).
- Include all ACPI/platform devices at detail/all levels instead of silently truncating at 80,
  and apply `--limit` only to the final inventory.
- Drop implausible temperature min/max/crit sentinels and the `-256` wireless noise sentinel.
- Fill filesystem usage for bind mounts omitted by a plain `df -P -k`; count all loaded
  kernel modules in the driver section.
- Improve text tables (full IPv4/MAC in normal network view, separate mount table, wider
  default), quiet Markdown/HTML output, empty-filter messages, and `--verbose` diagnostics.
- Sanitize terminal control characters and Markdown/CSV metacharacters in reports; never echo
  a user-supplied API token in quiet startup output; exempt `/healthz` from rate limiting.
- Make `install.sh` find a rustup cargo in `~/.cargo/bin` when PATH is minimal.
- Add regression tests for IPv4 parsing, wireless sentinels, control-character stripping,
  Markdown/CSV escaping and unknown commands.

## 0.1.0

Initial release.

- Cross-platform `mi` command with the specification grammar (COMMAND + MAIN + secondary + flags).
- Sections: system, CPU, memory, GPU, disk, network, display, sensor, battery, device, driver,
  problem, health.
- Linux/Android/OpenHarmony sysfs/procfs collectors, Windows PowerShell/CIM backend, fallback
  collector for other platforms.
- Text, plain, JSON, CSV, Markdown and HTML output.
- Read-only HTTP API, Prometheus metrics and a build-free multi-window dashboard.
- Privacy default masks, strict mode and explicit reveal.
- Token-protected non-loopback binds, Host/Origin validation, CORS, rate limiting and security
  headers.
- Unit, integration and cross-target checks; CI, installer scripts and systemd unit example.

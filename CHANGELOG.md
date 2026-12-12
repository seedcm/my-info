# Changelog

All notable changes to this project are documented here.

## 中文摘要

- 新增 `app`/`W` 信息域：进程、窗口、应用实时查看，支持 `--pid`、`--process`、
  `--window`、`--application` 和 `--lock`/`-lockN` 周期刷新。
- 每个大类新增中英双子项，支持裸名称、`section.item`、中文别名、字段/表格/列/行过滤，
  JSON 同步过滤行数据并记录 `items`。
- CLI 输出、帮助、仪表盘全面中英双语：`--lang`、`MI_LANG`、`?lang=`。
- 新增 `mi explain`、`mi problem -d` 排查表、问题 JSON `inspect[]` 和仪表盘排查提示。
- 新增 `scripts/update.sh` 与 `docs/update.md`，覆盖在线 GitHub/Gitee、本地/离线更新、
  安装、卸载和服务重启。
- 默认完整显示本机主机名、MAC、序列号、UUID、IP、进程命令和窗口标题；`--strict` 才遮蔽。
- 裸 `mi` 显示 01–20 编号菜单；`mi 01`、`mi 0101`、`mi hostname` 等直接显示对应即时信息；`mi all` 保留完整报告，`mi summary` 保留简短概览。
- 文本表格取消列截断和行数限制；挂载点、详情、摘要、设备、驱动、进程均完整显示。
- SECURITY、命令/API/架构/平台/隐私文档、安装脚本、测试脚本和 systemd 示例补充中文说明；仪表盘默认中英双语。
- 修复多网卡同网段 IPv4 归属、ACPI/平台设备上限、传感器无效极值、无线噪声哨兵、
  bind mount 用量、驱动模块遗漏、quiet 空标题、过滤空表、healthz 限流、token 回显、
  终端控制字符/Markdown/CSV 注入等问题。
- 测试、Clippy、Windows/Android/OpenHarmony 交叉检查、冒烟和隐私扫描全部通过。

## Unreleased

New capabilities:

- **Numbered menu**: bare `mi` prints a bilingual 01–20 tree; `mi 01`, `mi 0101`,
  `mi hostname`, `mi windows` and other English/Chinese names print the matching live data.
  `mi index -j` (or bare `mi -j`) emits the `mi.menu/v1` catalogue.
- **Target monitor** (`monitor`): follow an app/window/process with all, direct, none or
  depth-limited descendants; one-shot or `-lockN` live; includes process tree, windows and
  CPU/memory/temperature/GPU summary. `parent_pid`/`depth`/`monitor` metadata added to JSON.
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
- Privacy modes: complete standard values, explicit strict masking and compatibility reveal.
- Token-protected non-loopback binds, Host/Origin validation, CORS, rate limiting and security
  headers.
- Unit, integration and cross-target checks; CI, installer scripts and systemd unit example.

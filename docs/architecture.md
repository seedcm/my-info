# Architecture / 架构

## 中文说明

my-info 是本地、只读、单二进制的系统与硬件采集工具，目标：

- Linux、Windows、Android、OpenHarmony 使用同一套命令/JSON/API；
- 低开销、无异步运行时、无常驻后台进程；
- CLI、JSON、HTTP API 共享同一个 `Report`；
- 默认完整显示本机信息，`--strict` 主动遮蔽；
- 不使用 shell、不执行用户输入、不发起出站网络请求。

### 工作区

```text
crates/mi-core/      数据模型、采集引擎、渲染
  model.rs           Report 结构（schema v1）
  engine.rs          请求编排、行级子项过滤、排序
  sections.rs        信息域位集合与详细级别
  items.rs           中英双子项注册表与聚焦选择
  menu.rs            01–20 编号/英文菜单树与聚焦映射
  inspect.rs         目标/子进程策略（none/direct/depth/all）
  collectors/…       ProcessInfo.parent_pid/depth 进程树
  lang.rs            auto/en/zh/both 标签翻译
  diagnostics.rs     问题代码排查指南
  context.rs         单次报告缓存、目标选择与 fixture 根目录
  collectors/        Linux / Windows / fallback 采集器
  render/            text / JSON / CSV / Markdown / HTML
crates/mi-cli/       二进制、参数、配置、帮助、HTTP 服务
  args.rs            语法、子项、目标、lock
  help.rs            双语/组合帮助与 explain
  server.rs          HTTP/1.1 API 与静态 UI
docs/                命令、API、架构、平台、隐私、更新文档
scripts/             冒烟、隐私扫描、更新脚本
packaging/systemd/   systemd 用户服务示例
```

### 数据流

1. `args.rs` 解析命令、编号/英文菜单、信息域、子项、目标、格式、级别和选项；裸 `mi` 默认显示菜单。
2. `config.rs` 合并 CLI > 环境变量 > 配置文件 > 默认值。
3. `engine.rs` 创建 `Context`，注册表按平台选择采集器。
4. 采集器读取 `/proc`/`/sys`、固定 PowerShell/CIM 或回退数据，写入 `Report`。
5. 引擎填充诊断命令、应用行级子项过滤并排序。
6. `render/` 生成文本/JSON/CSV/Markdown/HTML；`server/` 复用同一报告。
7. 文本渲染器不做列截断/行截断，完整显示；UI 用浏览器滚动展示完整表格。

### 关键设计

- `#![forbid(unsafe_code)]`；运行时依赖仅 serde、serde_json、getrandom。
- `Collector` 只暴露 `id`、`sections`、`collect`；panic 被隔离成报告 note。
- `Context` 缓存 PCI/USB/挂载/df/进程等重复读取。
- 网络地址优先 `ip -o -4 addr`，缺失时回退 fib_trie；df 对 bind mount 补查。
- 子项在视图层做字段/表格/列/行过滤，在 JSON 层同步过滤行级列表。
- 隐私标准模式完整显示，严格模式主动遮蔽；所有输出共享策略。
- 测试覆盖解析器、应用/窗口、子项、语言、诊断、隐私、HTTP 和渲染。

## English

## Goals

my-info is a local, read-only inventory tool. It should:

- work as a single command on Linux, Windows, Android and OpenHarmony;
- stay responsive and low-overhead on small machines;
- expose exactly the same data through the CLI, JSON and HTTP API;
- never leak identifying values by default;
- never make an outbound network request, and never need a background agent.

Non-goals: monitoring daemons, historical metrics storage, remote agents, GUI toolkits,
privileged firmware flashing, or a plugin marketplace.

## Language and dependencies

Rust with the standard library, serde, serde_json and getrandom (API tokens only). There is
no async runtime and no C dependency. `#![forbid(unsafe_code)]` is enabled in every crate.
The release profile uses thin LTO, one codegen unit and strip.

Rust gives a single binary, predictable memory use, memory safety and first-class targets for
Linux, Windows, Android and OpenHarmony. A scripting runtime would be simpler to package on
desktop Linux but awkward on Android/OpenHarmony and would add a large runtime.

## Workspace

```text
my-info/
  Cargo.toml                 workspace, release profile, lints
  crates/mi-core/
    src/model.rs             Report and section structs (schema v1)
    src/engine.rs            Request -> Report orchestration
    src/sections.rs          Sections bit set, Level
    src/privacy.rs           redaction policy
    src/items.rs             bilingual sub-item registry
    src/menu.rs              01-20 numbered/English menu tree and focus selectors
    src/lang.rs              auto/en/zh/both label translation
    src/diagnostics.rs       problem-code inspection guides
    src/context.rs           per-report typed cache, targets and fixture root
    src/hwdb.rs              pci.ids / usb.ids lookup and class names
    src/util.rs              parsing, formatting, base64, mount escapes
    src/time.rs              UTC ISO-8601 without chrono
    src/collectors/
      mod.rs                 Collector trait, registry, platform metadata
      linux/                 /proc, /sys, EDID, df, ip, hyprctl/wmctrl, getprop, param
      windows/               one fixed PowerShell/CIM query + mapping
      fallback.rs            minimal platform report
    src/render/
      view.rs                renderer-neutral sections and tables
      text.rs                coloured terminal output
      csv.rs, markdown.rs, html.rs
  crates/mi-cli/
    src/main.rs              exit codes
    src/args.rs              grammar parser, items/targets/lock
    src/config.rs            file/env/CLI precedence, language
    src/help.rs              bilingual help, combination help, explain
    src/commands.rs          dispatch, export, watch, selftest
    src/server.rs            HTTP/1.1 server, API, assets
    src/browser.rs           browser launcher
    web/                     HTML, CSS, JS (embedded at compile time)
  docs/                      this documentation
  scripts/                   smoke test, privacy scan, update helper
  packaging/systemd/         example user unit
```

## Data flow

```text
argv -> args::Args -> config::Settings -> engine::Request
                                         |
                                   engine::collect
                                         |
                         +---------------+----------------+
                         |                                |
                 collector registry                  Context cache
                 (platform selected at compile time)  (Arc<T> values)
                         |
                    Report (model.rs)
                         |
          +--------------+--------------+
          |                             |
      render::view                 serde_json
      text/csv/md/html             CLI/API clients
```

`Engine::collect` creates a `Context` with the detail level, privacy policy, CPU sample
window, device cap and a fixture root (tests only). It builds the requested section set,
runs matching collectors, catches panics into notes and sorts devices/problems/sensors.

The report is stateless. The HTTP server keeps a short-lived, in-memory cache keyed by the
section set; there is no cross-process state.

## Collector framework

```rust
pub trait Collector: Send + Sync {
    fn id(&self) -> &'static str;
    fn sections(&self) -> Sections;
    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()>;
}
```

The platform registry is a compile-time choice:

- Linux/Android/OpenHarmony: one collector per domain in `collectors/linux`.
- Windows: one backend per section sharing a single CIM snapshot.
- Other platforms: a small fallback collector.

A collector degrades gracefully and writes notes to the report. An unexpected panic is
isolated with `catch_unwind` so one broken source cannot destroy the whole report.

### Context cache

Collectors share expensive results through `Context::cached`:

```rust
let pci = ctx.cached("linux.pci", || read_pci(ctx));
let mounts = ctx.cached("linux.mounts", || parse_mounts(...));
```

The cache is a `Mutex<HashMap<&'static str, Arc<dyn Any + Send + Sync>>>` and is scoped to one
report. This avoids duplicate PCI/USB/mount/df reads between `device`, `problem`, `gpu` and
`storage`, with no global mutable state and no cross-request staleness.

## Linux backend

Sources:

- `/proc`: cpuinfo, stat, meminfo, loadavg, uptime, mounts, modules, fib_trie, if_inet6,
  net/route, net/wireless, net/dev.
- `/sys`: DMI, firmware/EFI, CPU topology and cpufreq, block devices, PCI, USB, platform,
  ACPI, DRM/EDID, hwmon, thermal, power_supply, network.
- `df -P -k` for filesystem usage, with one extra fixed call for bind mounts omitted by
  the global listing.
- `pci.ids`/`usb.ids` from the distribution for friendly names.

Notable implementation details:

- PCI devices are read from `/sys/bus/pci/devices/*`, including driver symlinks, AER
  counters, runtime power status and PCIe link width/speed. Unbound devices become findings.
- USB interfaces are enumerated separately from devices so composite devices are represented
  correctly; unbound interfaces are reported.
- EDID is parsed directly from the DRM connector; no external tool is used.
- IPv4 addresses come from `ip -o -4 addr`; `/proc/net/fib_trie` plus `/proc/net/route`
  is a fallback when `ip` is unavailable. fib_trie alone cannot distinguish two interfaces
  on the same subnet, so the fallback is approximate. IPv6 comes from `/proc/net/if_inet6`.
- Disk usage is mapped to sysfs block devices by mount source and partitions; LVM device
  mapper names are resolved with `canonicalize`.
- Platform/ACPI devices are filtered in normal detail to avoid processor/bridge noise; detail
  and all levels include everything.
- Android adds `getprop` for product/OS fields and `wm size` for the internal display.
- OpenHarmony adds `param get` for product, build and device type.

Limitations are documented in [platforms.md](platforms.md).

## Windows backend

One fixed PowerShell script is embedded in the binary, UTF-16LE + base64 encoded and passed
with `-EncodedCommand`. It queries CIM/WMI for OS, computer, BIOS, board, enclosure,
processors, physical memory, page files, video controllers, monitors, disks, partitions,
logical disks and logical-drive mappings, network adapters/configurations, batteries, thermal
zones, PnP entities, signed drivers, running system drivers and a CPU performance counter.

Output is one JSON object. The Rust side maps it with small helpers and applies the same
privacy policy as Linux. A single snapshot is cached per report, so `mi all` runs one
PowerShell process. The process has a 25-second timeout, stdout cap, no stdin, no shell and
no user interpolation. If PowerShell is unavailable the report degrades to notes and empty
sections.

The Windows path is compiled and cross-checked on every CI run. `mi selftest` and the CLI
integration tests run on Windows CI, but runtime WMI behaviour can vary across Windows
editions and stripped images.

## Renderers

`render::view` turns a `Report` into sections with key/value fields and tables. This keeps
text, CSV, Markdown and HTML consistent and avoids each format re-implementing field rules.

- Text adds colour and aligned columns; values are never truncated with `...` (long lines wrap in the terminal).
- CSV is a tidy `section,table,item,column,value` stream.
- Markdown and HTML are self-contained export formats.
- JSON bypasses the view and serialises the model directly; `--compact` removes whitespace.
- Detail levels select fields and inventory depth, but the renderer does not truncate rows or
  cells; JSON, text, CSV, Markdown and HTML all show complete values. `--limit` is the only
  explicit inventory cap.

## CLI

`mi-cli` is intentionally thin:

- `args.rs` parses the specification grammar, including numbered/English menu selectors; conflicts are rejected early. A bare `mi` defaults to the numbered index.
- `config.rs` merges defaults, JSON config, environment and CLI flags, then validates.
- `commands.rs` dispatches, writes files with mode `0600`, runs the watch loop, starts the
  server and implements `caps`/`config`/`selftest`.
- `server.rs` owns the HTTP implementation and static assets.
- `browser.rs` launches Chromium-family app windows or the default browser.

Exit codes: 0 success, 1 runtime, 2 usage.

## HTTP server

The server uses blocking standard-library threads, not async:

- fixed 8 concurrent connections, 64-slot accept path, 503 when busy;
- 16 KiB headers, 10 s read timeout, 30 s write timeout, no request bodies;
- one request per connection (`Connection: close`), HTTP/1.1 only;
- fixed routing table with embedded assets; no filesystem traversal;
- per-IP fixed-window rate limit;
- constant-time token comparison;
- Host validation for loopback binds, explicit Origin/CORS validation, strict security headers;
- short-lived report cache (default 1.5 s) to make polling cheap.

See [api.md](api.md) for endpoints.

## Web UI

`web/index.html`, `app.js` and `style.css` are embedded with `include_str!`. There is no
Node/npm build step. The UI:

- reads `panel`, `mode=window`, `refresh` and `title` from the query string;
- stores the token from the URL fragment, then removes it from the address bar;
- fetches only the visible panel's sections, with `compact=1`;
- uses `textContent` for all data (no HTML injection);
- supports light/dark/auto themes, keyboard shortcuts, filtering and per-row device details;
- opens pinned windows with `window.open` and passes the token only in the URL fragment.

The server only supplies static files; there is no templating, no server-side session and no
cookie.

## Testing

- Unit tests cover parsers (meminfo, cpuinfo, mounts, df, ip, fib_trie, routes, EDID), app
  /proc and Hyprland parsing, items, language labels, diagnostics, privacy,
  time, hwdb, args, lock/target grammar, HTTP helpers and renderers.
- CLI integration tests spawn the binary and validate JSON, formats, config and exit codes.
- Cross-target `cargo check --all-targets` validates Windows, Android and OpenHarmony code.
- CI runs fmt, clippy with `-D warnings`, tests and cross-checks.
- `scripts/smoke.sh` exercises a real server; `scripts/privacy-scan.sh` prevents accidental
  host/user data in the repository.

## Extending

To add a section:

1. Add the variant/bit to `Sections` and the model field.
2. Implement a `Collector` in the platform module and register it.
3. Add a renderer view branch and a UI panel.
4. Add tests and document the field.

To add a platform: implement `collectors::<platform>::collectors()` and select it in
`collectors/mod.rs`; the data model, CLI, API and renderers stay unchanged.

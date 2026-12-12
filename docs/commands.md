# Command reference / 命令参考

## 中文说明

### 语法

```text
mi [COMMAND] [MAIN...] [items...] [secondary...] [-flags...]
mi <CODE|NAME> [options]        # 01 / 0101 / hostname / windows
```

- `COMMAND`：命令全拼或缩写，例如 `system` / `sys`、`device` / `dev`；省略时显示编号菜单。
- `CODE`/`NAME`：`01`–`20`、四位子编号（如 `0101`）或英文/中文名称（如 `hostname`、`windows`）；直接显示对应即时信息。
- `MAIN`：1 个或多个大写信息域字母，如 `SCM`、`A`；覆盖命令默认信息域。
- `items`：子项名称，如 `mi cpu usage`、`mi app window`；重名时用 `cpu.usage`，
  也可用 `--item` 显式指定。中文别名有效，如 `mi cpu 使用率`。
- `secondary`：小写行为/格式字母，如 `jd`、`bn`。
- `-flags`：短选项/长选项，如 `-j`、`-o report.json`、`--filter usb`。
- 命令后可直接写域名，如 `mi watch disk`；也支持大写 `mi watch D`。
- 单条命令后加 `--help` 或 `?`，显示解析后的完整组合帮助。
- `--` 结束选项解析；其余无法识别的 token 报用法错误。

### 命令

| 命令 | 缩写 | 作用 |
| --- | --- | --- |
| `index` | `menu`, `tree` | 编号菜单（裸 `mi` 默认） |
| `summary` | `sum`, `overview` | 简短概览（显式） |
| `all` | `everything`, `full` | 所有信息域 |
| `system` | `sys`, `os` | 操作系统、固件、主板、机箱、时区 |
| `cpu` | `proc` | 处理器型号、拓扑、频率、缓存、特性 |
| `memory` | `mem`, `ram` | 内存、交换空间、内存条、NUMA |
| `gpu` | `graphics`, `video` | 显卡、驱动、显存、温度、利用率 |
| `disk` | `storage`, `drive` | 块设备、分区、挂载、容量 |
| `network` | `net`, `nic` | 网卡、地址、流量、无线信号 |
| `display` | `screen`, `monitors` | 显示器、接口、EDID、分辨率、刷新率 |
| `sensor` | `temp`, `thermal` | 温度、风扇、电压、电流、功率 |
| `battery` | `bat` | 交流电源、电池、健康度 |
| `device` | `dev`, `hw` | PCI/USB/平台/ACPI 设备（含未绑定） |
| `driver` | `drv` | 已加载模块与已绑定驱动 |
| `monitor` | `focus`, `target` | 跟踪应用/窗口/进程及其子进程，附带系统与硬件摘要 |
| `app` | `apps`, `ps`, `task` | 进程、窗口、应用实时信息 |
| `problem` | `prob`, `prb`, `issue` | 无驱动、未知、故障、过热等问题 |
| `health` | `hlt`, `check` | 健康汇总与检查项 |
| `explain` | `why`, `inspect`, `diagnose` | 解释问题代码/子项并给出排查命令 |
| `serve` | `srv` | JSON API 与仪表盘服务 |
| `ui` | `gui`, `win` | 打开一个或多个仪表盘窗口 |
| `watch` | `mon` | 终端周期刷新 |
| `export` | `exp` | 导出报告文件 |
| `caps` | `features` | 当前平台能力和信息域 |
| `config` | `cfg` | 查看或初始化配置 |
| `version` | `ver` | 版本 |
| `help` | `h`, `?` | 帮助 |
| `selftest` | `test` | 内部自检 |
| `license` | `lic` | MIT 许可证 |

### 编号菜单与英文参数

```bash
mi            # 显示 01-20 编号菜单
mi 01         # 系统即时信息
mi 0101       # 主机名
mi hostname   # 同上（英文参数）
mi windows    # 17 窗口
mi 1602       # 进程 CPU
mi 20         # 全部信息（等同 mi all）
mi all -j     # 完整 JSON（裸 mi -j 是菜单 JSON）
```

| 编号 | 中文 | English |
| --- | --- | --- |
| 01 | 系统 | System |
| 02 | 处理器 | Processor |
| 03 | 逻辑处理器 | Logical processors |
| 04 | 内存 | Memory |
| 05 | NUMA 节点 | NUMA nodes |
| 06 | 显卡 | GPU |
| 07 | 磁盘 | Disk |
| 08 | 挂载点 | Mount points |
| 09 | 网络 | Network |
| 10 | 无线 | Wireless |
| 11 | 显示 | Display |
| 12 | 传感器 | Sensors |
| 13 | 电池 | Battery |
| 14 | 设备 | Devices |
| 15 | 驱动 | Drivers |
| 16 | 应用与进程 | Applications and processes |
| 17 | 窗口 | Windows |
| 18 | 问题 | Problems |
| 19 | 健康 | Health |
| 20 | 全部 | All |

子编号为四位（如 `0101`）；英文/中文名称唯一时可直接使用，重名时用编号（例如
`model` 对应 `0201` 和 `1101`，需写 `mi 0201` 或 `mi 1101`）。

### 目标监控 `monitor`

```bash
mi monitor steam                       # 一次性：进程树 + 硬件摘要
mi monitor steam -lock1                # 每 1 秒刷新（终端）
mi monitor "YouTube" --children direct # 窗口目标 + 直接子进程
mi monitor --pid 15723 --depth 2       # 精确 PID，最多 2 层子进程
mi monitor steam --no-children         # 只看目标进程
mi monitor steam --children all        # 默认：全部后代
mi monitor --window foot --children all
```

- 位置参数按进程名、窗口标题/类匹配，不会误匹配启动脚本的命令行。
- `--process` 显式使用进程名/命令行子串，范围更宽。
- `--children all` 默认；`direct` 直接子进程；`none` 不含子进程；数字或
  `--depth N` 限制层数。
- 输出：目标、根 PID、子进程策略、进程树、窗口，以及 CPU/负载、内存、CPU 温度、
  GPU 温度和利用率摘要。`-lock1` 需要交互式终端。

### 信息域字母

| 字母 | 信息域 | 内容 |
| --- | --- | --- |
| `A` | all | 全部 14 个信息域 |
| `S` | system | 系统、固件、主板、机箱、时区 |
| `C` | cpu | 型号、核心、频率、缓存、特性 |
| `M` | memory | 内存、交换、内存条、NUMA |
| `G` | gpu | 显卡、驱动、显存、温度、利用率 |
| `D` | disk | 块设备、挂载、容量 |
| `N` | network | 接口、地址、计数、无线 |
| `V` | display | 接口、EDID、模式、刷新率 |
| `T` | sensor | hwmon 和 thermal 读数 |
| `B` | battery | 电源与电池 |
| `E` | device | PCI、USB、平台、ACPI |
| `R` | driver | 已加载模块和已绑定驱动 |
| `W` | app | 进程、窗口、应用 |
| `P` | problem | 问题与严重级别 |
| `H` | health | 汇总检查 |

### 小写行为参数

| 参数 | 作用 | 冲突 |
| --- | --- | --- |
| `j` | JSON | 其他格式 |
| `c` | CSV | 其他格式 |
| `m` | Markdown | 其他格式 |
| `h` | HTML | 其他格式 |
| `t` | 文本表格 | 其他格式 |
| `p` | 纯文本 | 其他格式 |
| `b` | 简略 | `d`、`a` |
| `d` | 详细 | `b`、`a` |
| `a` | 全部细节 | `b`、`d` |
| `n` | 无颜色 | 无 |
| `q` | 安静（隐藏标题/备注） | 无 |
| `v` | 诊断耗时 | 无 |
| `w` | 周期刷新 | 服务/配置/帮助 |
| `s` | 严格隐私（主动遮蔽） | `--reveal` |
| `r` | 显示原始值（兼容） | `--strict` |

### 子项、目标与锁定

```bash
mi cpu usage
mi cpu usage freq
mi display fps
mi sensor temp fan
mi battery health
mi device pci
mi problem warning
mi app --process firefox cpu -lock2
mi app --window YouTube --item app.window -lock1
```

- `--item <名称>` / `-I <名称>`：可重复，支持 `section.item` 和中文别名。
- `--pid`、`--process`、`--window`、`--application`：应用目标，多个条件取并集。
- `--lock`、`-lock2`、`-lock=2`、`-k2`：锁定焦点并隐含 `--watch`；需要交互式终端，
  只支持 text/plain，不能写文件或用于服务命令。
- 子项对文本/CSV/Markdown/HTML 做字段/表格/列/行过滤；JSON 保持稳定字段集，
  同步过滤行级数据并在 `items` 记录焦点。

### 常用选项

| 选项 | 说明 |
| --- | --- |
| `--format <name>` | text、plain、json、csv、markdown、html |
| `--level <name>` | brief、normal、detail、all |
| `--sections <list>` | 按名称或字母选择信息域 |
| `--item, -I <name>` | 选择子项 |
| `--pid/--process/--window/--application` | 应用目标 |
| `--lock[=N]`, `-lockN` | 锁定并每 N 秒刷新 |
| `--lang <auto/en/zh/both>` | 输出语言；帮助始终双语 |
| `--strict` / `--reveal` | 主动遮蔽 / 兼容完整值 |
| `--filter` | 过滤设备/驱动/问题/进程/窗口行 |
| `-L, --limit` | 设备/进程清单上限（1-100000，默认 100000） |
| `--cpu-sample-ms` | CPU/进程采样窗口（0-2000） |
| `-o, --output` | 写文件，按扩展名推断格式 |
| `-i, --refresh` | 刷新间隔，0 关闭 UI 自动刷新 |
| `--compact` | 紧凑 JSON |
| `--color` | auto/always/never |
| `--no-color`, `--quiet`, `--verbose` | 颜色/标题/诊断控制 |

### 退出码与配置

- 0：成功；1：运行时错误（绑定、I/O、配置损坏）；2：用法错误。
- 配置优先级：`--config` > `MI_CONFIG` > `$XDG_CONFIG_HOME/my-info/config.json` >
  `$HOME/.config/my-info/config.json`（Windows 为 `%APPDATA%\my-info\config.json`）。
- 配置优先级：CLI > 环境变量 > 配置文件 > 内置默认值；配置文件不保存 token。
- 环境变量：`MI_CONFIG`、`MI_FORMAT`、`MI_LEVEL`、`MI_COLOR`、`MI_LANG`、
  `MI_PRIVACY`、`MI_REFRESH_SECONDS`、`MI_CPU_SAMPLE_MS`、`MI_DEVICE_LIMIT`、
  `MI_PORT`、`MI_BIND`、`MI_ALLOW_ORIGIN`、`MI_CACHE_TTL_MS`、`MI_RATE_LIMIT`、
  `MI_API_TOKEN`、`NO_COLOR`、`COLUMNS`。

### 示例

```bash
mi              # 编号菜单 / numbered menu
mi summary
mi all
mi cpu usage --lang both
mi app --process firefox cpu -lock2
mi display fps -lock2
mi problem -d
mi explain pci.no_driver
mi cpu usage --help
mi serve -p 8787 --open
mi ui --panel app --panel device
mi export -o report.json
```

## Grammar

```text
mi [COMMAND] [MAIN...] [items...] [secondary...] [-flags...]
mi <CODE|NAME> [options]        # 01 / 0101 / hostname / windows
```

The parser follows this order:

1. A first positional token matching a command name or alias becomes the command.
2. Tokens consisting only of uppercase letters (1-8) are MAIN section selectors. Multiple
   groups are unioned; `A` selects everything.
3. Tokens consisting only of lowercase letters (1-8) are secondary parameters. Multiple
   groups are unioned; conflicting formats or detail levels are rejected.
4. Dashed options are parsed anywhere before `--`. `--` ends option parsing.
5. After a command, a multi-character domain name (such as `disk` in `mi watch disk`) selects
   that section. Uppercase groups remain the formal specification syntax.
6. A known sub-item (for example `usage` in `mi cpu usage`) focuses the section. For a
   single-section command, sub-items win over a colliding section name (`mi app cpu` means
   the app CPU item). Use `--item section.item` for an explicit qualified form.
7. `--pid`, `--process`, `--window` and `--application` select app targets and add the app
   section automatically.
8. Any other non-empty token is an error, except a help topic after `mi help`; a trailing `?`
   or `--help` shows help for the resolved combination.

If no command is given:

- with no code/name: the command is `index` and prints the numbered menu;
- with a code/name: the command is `index` and prints that node's data;
- with MAIN: the command is `all` and only the selected domains are collected;
- `mi summary` is the explicit brief overview; `d`/`a`/`--level` overrides detail.

MAIN overrides the command's default sections. For example `mi cpu S` selects only the
system section, and `mi all SCM` selects system, CPU and memory. `--sections` takes
precedence over MAIN.

## Commands

| Command | Aliases | Default sections |
| --- | --- | --- |
| `index` | `menu`, `tree` | none; numbered menu (bare `mi`) |
| `summary` | `sum`, `overview` | curated overview set, brief |
| `all` | `everything`, `full` | all |
| `system` | `sys`, `os` | system |
| `cpu` | `proc` | cpu |
| `memory` | `mem`, `ram` | memory |
| `gpu` | `graphics`, `video` | gpu |
| `disk` | `storage`, `drive` | disk |
| `network` | `net`, `nic` | network |
| `display` | `screen`, `monitors` | display |
| `sensor` | `temp`, `thermal` | sensor |
| `battery` | `bat` | battery |
| `device` | `dev`, `hw` | device |
| `driver` | `drv` | driver |
| `problem` | `prob`, `prb`, `issue` | problem |
| `health` | `hlt`, `check` | health |
| `monitor` | `focus`, `target` | system, cpu, memory, gpu, sensor, app |
| `app` | `apps`, `ps`, `task` | app (processes + windows) |
| `explain` | `why`, `inspect`, `diagnose` | none |
| `serve` | `srv` | server, all |
| `ui` | `gui`, `win` | server, all |
| `watch` | `mon` | all, live |
| `export` | `exp` | all or selected |
| `caps` | `features` | none |
| `config` | `cfg` | none |
| `version` | `ver` | none |
| `help` | `h`, `?` | none |
| `selftest` | `test` | internal |
| `license` | `lic` | none |

## Numbered menu and English selectors

```bash
mi            # numbered menu 01-20
mi 01         # live system data
mi 0101       # hostname
mi hostname   # same (English selector)
mi windows    # 17 windows
mi 1602       # process CPU
mi 20         # everything (same as mi all)
mi all -j     # complete JSON (bare mi -j is menu JSON)
```

Codes are two digits for groups and four for children. Unique English/Chinese names work
directly; ambiguous names require a code (for example `model` is `0201` or `1101`).

## Target monitor

```bash
mi monitor steam                       # one-shot: tree + hardware summary
mi monitor steam -lock1                # refresh every second
mi monitor "YouTube" --children direct # window target + direct children
mi monitor --pid 15723 --depth 2       # exact PID, at most two levels
mi monitor steam --no-children         # roots only
mi monitor steam --children all        # default: every descendant
```

Positional targets match process names and window title/class (not command lines);
explicit `--process` matches command lines too. `--children` accepts `all`, `direct`,
`none` or a depth; `--depth N` is equivalent. Output includes target roots, the process
tree, matched windows, and CPU/load, memory, CPU temperature and GPU summary. `-lock1`
requires an interactive terminal.

## MAIN letters

| Letter | Domain | Notes |
| --- | --- | --- |
| `A` | all | All 14 sections |
| `S` | system | OS, firmware, board, chassis, timezone |
| `C` | cpu | Model, topology, frequencies, caches, features |
| `M` | memory | RAM, swap, modules, NUMA |
| `G` | gpu | PCI/DRM/NVIDIA and Android extras |
| `D` | disk | Block devices and mounted filesystems |
| `N` | network | Interfaces, addresses, counters, wireless |
| `V` | display | Connectors, EDID, modes |
| `T` | sensor | hwmon and thermal zones |
| `B` | battery | AC and battery devices |
| `E` | device | PCI, USB, platform and ACPI devices |
| `R` | driver | Loaded modules and bound drivers |
| `W` | app | Processes, windows and live application activity |
| `P` | problem | Derived findings with severities |
| `H` | health | Aggregated checks |

## Secondary letters

| Letter | Effect | Conflicts |
| --- | --- | --- |
| `j` | JSON | other formats |
| `c` | CSV | other formats |
| `m` | Markdown | other formats |
| `h` | HTML | other formats |
| `t` | text/table | other formats |
| `p` | plain text | other formats |
| `b` | brief | `d`, `a` |
| `d` | detail | `b`, `a` |
| `a` | all detail | `b`, `d` |
| `n` | no colour | `--color always` if both? none |
| `q` | quiet | none |
| `v` | verbose diagnostics | none |
| `w` | watch mode | server/config/help commands |
| `s` | strict privacy | `--reveal` |
| `r` | reveal identifiers | `--strict` |

## Options

### Output

| Option | Description |
| --- | --- |
| `-j, --json` | JSON |
| `-c, --csv` | CSV |
| `-m, --markdown` | Markdown |
| `--html` | HTML |
| `--text` | text |
| `--plain` | plain text |
| `--format <text/plain/json/csv/markdown/html>` | choose format |
| `--level <brief/normal/detail/all>` | choose detail |
| `--compact` | compact JSON |
| `-q, --quiet` | hide headings and notes |
| `-n, --no-color` | disable ANSI colour |
| `--color <auto/always/never>` | colour policy |

### Data selection

| Option | Description |
| --- | --- |
| `--sections <list>` | comma-separated names or letters; overrides MAIN |
| `-f, --filter <text>` | case-insensitive filter for device/driver/problem/process/window tables |
| `-L, --limit <n>` | inventory device/process cap (1-100000; default 100000) |
| `--device-limit <n>` | same as `--limit` |
| `--cpu-sample-ms <0-2000>` | CPU/process utilisation sample window; `0` disables sampling |
| `--item, -I <name>` | focus a sub-item; repeatable and composable (`cpu.usage`) |
| `--pid <pid>` | select process by PID (comma-separated) |
| `--process <name>` | select process by name/command substring |
| `--window <text>` | select window by title/class substring |
| `--application <name>` | select application/process/window by name |
| `--lock[=N]`, `-lockN` | pin focus, implies watch, refresh every N seconds |
| `--lang <auto/en/zh/both>` | output labels; help remains bilingual |

### Items and targets

Sub-items select rendered fields, tables, columns or rows. They work in text/CSV/Markdown/HTML;
JSON keeps the stable field set, filters row-level lists (devices, problems, sensors, processes,
windows, drivers) and records focus in `items`. Bare item names must be unique in the selected
section; otherwise use `section.item`.

```bash
mi cpu usage
mi cpu usage freq
mi display fps
mi device pci
mi problem warning
mi app --process firefox cpu -lock2
mi app --window YouTube --item app.window -lock1
mi app --pid 123 --application firefox --lang both
```

Target filters are unioned. `--lock`/`-lockN` need an interactive terminal and only support
text or plain output; they cannot write a file or run with server/config commands.

### Privacy

| Option | Description |
| --- | --- |
| `--strict` | hide IP addresses, MAC details and hostnames |
| `--reveal` | show serial numbers, UUIDs, MACs, hostnames and paths |
| `-s` | same as `--strict` |
| `-r` | same as `--reveal` |

### Server and UI

| Option | Description |
| --- | --- |
| `-b, --bind <ip>` | IP to bind; `localhost` means `127.0.0.1` |
| `-p, --port <port>` | `0` picks a free port |
| `-t, --token <token>` | API token; non-loopback binds require one |
| `--allow-origin <origin>` | explicit CORS origin (no wildcard) |
| `--cache-ttl <ms>` | report cache TTL (0-60000, default 1500) |
| `--rate-limit <n>` | requests/minute/IP (default 120) |
| `--panel <name>` | UI panel; repeat for multiple windows |
| `--window-size <WxH>` | app window size |
| `--app / --no-app` | use a Chromium app window when available |
| `--open / --no-open` | open a browser for `serve`/`ui` |
| `--title <text>` | extra window title hint |
| `-i, --refresh <seconds>` | watch/UI refresh interval; `0` disables dashboard auto refresh |

### Configuration

| Option | Description |
| --- | --- |
| `--config <path>` | config file |
| `--no-config` | ignore config |
| `--init` | write a default config |
| `--force` | overwrite existing config |

### Other

| Option | Description |
| --- | --- |
| `-h, --help` | general help, command help, or resolved combination help |
| `?` | trailing combination help after a command |
| `explain` | `mi explain <code|item|command>` for diagnostics |
| `-V, --version` | version |
| `-v, --verbose` | verbose diagnostics |
| `-w, --watch` | terminal refresh mode |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | success |
| 1 | runtime error (bind failure, I/O, invalid config file) |
| 2 | usage error (unknown command, option or parameter, invalid value) |

## Configuration

Path resolution order:

1. `--config <path>`
2. `MI_CONFIG` environment variable
3. `$XDG_CONFIG_HOME/my-info/config.json` or `$HOME/.config/my-info/config.json`
4. `%APPDATA%\my-info\config.json` on Windows

Precedence: CLI > environment > config file > built-in defaults. The config file never
contains a token. `mi config --init` writes mode `0600` on Unix.

Environment variables: `MI_CONFIG`, `MI_FORMAT`, `MI_LEVEL`, `MI_COLOR`, `MI_LANG`, `MI_PRIVACY`,
`MI_REFRESH_SECONDS`, `MI_CPU_SAMPLE_MS`, `MI_DEVICE_LIMIT`, `MI_PORT`, `MI_BIND`,
`MI_ALLOW_ORIGIN`, `MI_CACHE_TTL_MS`, `MI_RATE_LIMIT`, `MI_API_TOKEN`, `NO_COLOR`,
`COLUMNS`.

## Examples

```bash
mi              # numbered menu / 编号菜单
mi summary
mi system
mi cpu d
mi cpu dj
mi all A -j
mi all SCM
mi device a
mi device --filter usb
mi problem -j
mi problem -d
mi explain pci.no_driver
mi cpu usage --lang both
mi app --process firefox cpu -lock2
mi --sections cpu,memory -j
mi watch cpu -i 1
mi serve -p 8787 --open
mi ui --panel cpu --panel device
mi export -o report.md
mi config --init
mi help device
```

## Notes

- `mi cpu S` shows the system section, because MAIN overrides the command's sections.
- `-b` (dashed) means bind; `b` (positional lowercase) means brief.
- `-p` (dashed) means port; `p` (positional lowercase) means plain output.
- `--filter` only affects rendered tables, not JSON or CSV field values; use JSON for data pipelines.
- Watch mode requires a terminal and text/plain output.
- `--reveal` and `--strict` are mutually exclusive.

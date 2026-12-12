# my-info · 系统与硬件信息

[简体中文](README.md) | [English](README.en.md)

[![CI](https://github.com/seedcm/my-info/actions/workflows/ci.yml/badge.svg)](https://github.com/seedcm/my-info/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)

文档：[命令](docs/commands.md) · [API](docs/api.md) · [架构](docs/architecture.md) · [平台](docs/platforms.md) · [隐私](docs/privacy.md) · [更新](docs/update.md)

my-info（命令为 `mi`）是一个跨平台的系统与硬件信息工具：用一条命令和少量参数取出本机的
系统、CPU、内存、显卡、磁盘、网络、显示器、传感器、电池、PCI/USB/ACPI 设备、驱动和问题清单，
以终端、JSON、CSV、Markdown 或 HTML 输出，也可以启动本地 HTTP API 和可多开的仪表盘窗口。

项目按 `mi` 规格实现：

```text
命令(缩写或全拼) 主要参数(大写1或2个字母) 次要参数(小写1或2个字母) -次要参数
mi ABCDEFG... abcdefg... -abcdefg...
```

## 特性

- **编号菜单**：裸 `mi` 显示 01–20 中英菜单；`mi 01`、`mi 0101`、`mi hostname`、`mi windows` 直接显示对应即时信息。
- **命令 + 参数**：`mi system`、`mi cpu dj`、`mi all A -j`、`mi device a --filter usb` 等写法同时支持。
- **信息完整**：从操作系统和固件到未绑定驱动的 PCI/USB 接口；能指出无驱动、未知 ID、被禁用、PCIe 降速、温度偏高、磁盘将满和电池老化等问题。
- **多格式输出**：彩色终端表格、纯文本、JSON、CSV、Markdown、自包含 HTML。
- **本地接口**：只读 HTTP JSON API、Prometheus 指标，以及适合轮询的短时缓存；默认只监听 127.0.0.1。
- **应用/进程/窗口**：`mi app` 查看进程与窗口；`--pid`、`--process`、`--window`、`--application` 精确选择；`--lock2` 锁定焦点并每 2 秒刷新。
- **目标监控**：`mi monitor steam` 一次性显示指定应用/窗口/进程及全部子进程，并附带 CPU、内存、温度、GPU 摘要；`-lock1` 实时刷新。`--children direct|none|N` 控制子进程范围。
- **子项参数**：`mi cpu usage`、`mi display fps`、`mi device pci`、`mi problem warning` 等可组合，中英文别名均可。
- **多窗口**：`mi ui --panel cpu --panel device` 可以打开多个固定面板窗口；每个窗口只刷新自己的数据。
- **完整信息优先**：默认显示完整主机名、MAC、序列号、UUID、IP、进程命令和窗口信息；`--strict` 才主动遮蔽，便于分享报告。
- **低开销**：Linux 直接读取 `/proc` 与 `/sys`；单个静态二进制；没有异步运行时和常驻后台进程；只在 `serve`/`ui` 时监听端口。
- **可移植**：Rust 标准库 + serde；已验证 Linux、Windows 交叉编译、Android 与 OpenHarmony 目标。
- **双语与诊断**：输出标签、帮助、子项说明和仪表盘可显示中文/英文（`--lang` 或 `?lang=`）；`mi explain <code>` 给出问题原因和只读排查命令。
- **完整输出**：文本表格不再用 `...` 截断列或行；挂载点、详情、摘要、设备、驱动和进程都完整显示。

## 平台支持

| 平台 | 状态 | 后端 | 说明 |
| --- | --- | --- | --- |
| Linux | 完整 | `/proc`、`/sys`、`df`、`ip` | 所有主流发行版；无需 root |
| Windows | 已实现 | PowerShell/CIM（固定脚本） | Windows PowerShell 5.1+；需 CIM/WMI |
| Android | 可构建 | `/proc`、`/sys`、`getprop`、`wm` | SELinux 和应用沙箱会限制部分路径；窗口枚举通常不可用 |
| OpenHarmony | 可构建 | `/proc`、`/sys`、`param` | 部分设备限制 `/sys`；窗口枚举取决于系统能力 |
| macOS / BSD | 基础回退 | 标准库 | 只报告平台信息；贡献采集器即可扩展 |

## 快速开始

### 从源码构建

需要 Rust 1.85 或更新版本。

```bash
git clone https://github.com/seedcm/my-info.git
cd my-info
cargo build --release
./target/release/mi --help
```

只安装命令：

```bash
cargo install --path crates/mi-cli
mi --version
```

或者使用安装脚本（不需要 root）：

```bash
./install.sh                 # 安装到 ~/.local/bin
./install.sh --prefix /opt   # 自定义前缀
```

安装后确认：

```bash
command -v mi || export PATH="$HOME/.local/bin:$PATH"
mi version
mi help app
```

卸载（保留配置和报告）：

```bash
./install.sh --uninstall
# 或卸载到自定义前缀
./install.sh --prefix /opt --uninstall
# 如果用的是 cargo install
cargo uninstall my-info
```

Windows（PowerShell）：

```powershell
.\install.ps1                         # 安装到 %USERPROFILE%\.cargo\bin
.\install.ps1 -Prefix C:\tools       # 自定义前缀
.\install.ps1 -Prefix C:\tools -Uninstall
```

彻底清理时再手动删除 `~/.config/my-info/`（Windows 为 `%APPDATA%\my-info\`）；安装/卸载脚本不会删除配置、报告或服务文件。

Gitee 镜像（与 GitHub 同一提交）：

```bash
git clone https://gitee.com/seedcm/my-info.git
```

### 更新（在线或本地）

更新脚本只做三件事：**检查版本、快进拉取、重新构建并安装**；不会覆盖未提交的修改，也不会删除配置和报告。

```bash
# 1. 只检查是否有更新（GitHub）
./scripts/update.sh --check

# 2. 在线更新 GitHub 并重新安装
./scripts/update.sh

# 3. 从 Gitee 更新
./scripts/update.sh --remote gitee

# 4. 从本地源码/离线解压目录更新
./scripts/update.sh --local /path/to/my-info

# 5. 只构建，不安装
./scripts/update.sh --no-install
```

手动等价流程：

```bash
git pull --ff-only
cargo build --release --locked --package my-info
./install.sh --prefix "$HOME/.local"
systemctl --user restart my-info   # 如果启动了用户服务
```

离线更新：从 GitHub/Gitee Releases 或 `git bundle` 获取源码，解压后执行
`cargo build --release --locked` 和 `./install.sh`；也可把解压目录传给
`./scripts/update.sh --local <目录>`。更新后 `mi version` 应显示新版本，配置位于
`~/.config/my-info/config.json`，不会被更新脚本改写。

Windows 手动更新：

```powershell
git pull --ff-only
cargo build --release --locked --package my-info
.\install.ps1
```

使用 Git Bash 时也可以直接运行 `./scripts/update.sh`。

### 第一次运行

```bash
mi                 # 编号菜单（01-20）
mi 01              # 系统即时信息
mi 0101            # 主机名
mi hostname        # 主机名（英文参数）
mi system          # 系统完整信息
mi summary         # 简短总览
mi monitor steam   # 指定应用 + 全部子进程 + 硬件摘要
mi monitor steam -lock1  # 每 1 秒刷新
mi 20              # 完整信息（等同 mi all）
mi cpu j           # CPU，JSON
mi problem         # 只列问题
mi app             # 进程与窗口实时概览
mi app --process firefox cpu -lock2   # 锁定进程 CPU，每 2 秒刷新
mi display fps -lock2                 # 锁定刷新率
mi problem -d && mi explain pci.no_driver
mi export -o report.json
```

## 命令语法

```text
mi [COMMAND] [MAIN...] [items...] [secondary...] [-flags...]
mi <CODE|NAME> [options]        # 01 / 0101 / hostname / windows
```

- `COMMAND`：命令全拼或缩写，例如 `system` / `sys`、`device` / `dev`；省略时显示编号菜单。
- `CODE`/`NAME`：`01`–`20` 或英文/中文名称，例如 `mi 01`、`mi 0101`、`mi hostname`、`mi windows`；编号显示对应即时信息。
- `MAIN`：一个或多个大写字母组，选择要显示的信息域，例如 `SCM`、`A`。大写字母组会覆盖命令默认的信息域。
- `items`：命令后的子项名称，例如 `mi cpu usage`、`mi display fps`、`mi app window`；可用 `--item` 指定限定形式（如 `cpu.usage`）。
- `secondary`：一个或多个小写字母组，控制格式、详细程度和行为，例如 `jd`、`bn`。
- 命令后也可直接写域名英文名，例如 `mi watch disk`、`mi export cpu`；正式语法仍是 `mi watch D`。
- `-flags`：传统短选项和长选项，例如 `-j`、`-o report.json`、`--filter usb`。

### 命令

| 命令 | 缩写 | 作用 |
| --- | --- | --- |
| `index` | `menu`, `tree` | 编号菜单（裸 `mi` 默认） |
| `summary` | `sum`, `overview` | 简短总览（显式） |
| `all` | `everything`, `full` | 所有信息域 |
| `system` | `sys`, `os` | 操作系统、固件、主板、机箱 |
| `cpu` | `proc` | 处理器型号、拓扑、频率、缓存 |
| `memory` | `mem`, `ram` | 内存、交换、内存条 |
| `gpu` | `graphics`, `video` | 显卡和驱动 |
| `disk` | `storage`, `drive` | 块设备、分区、挂载、使用率 |
| `network` | `net`, `nic` | 网卡、地址、流量 |
| `display` | `screen`, `monitors` | 显示器、接口、EDID、分辨率 |
| `sensor` | `temp`, `thermal` | 温度、风扇、电压、功耗 |
| `battery` | `bat` | 电源和电池 |
| `device` | `dev`, `hw` | PCI/USB/平台/ACPI 设备清单 |
| `driver` | `drv` | 内核模块和已绑定驱动 |
| `problem` | `prob`, `prb`, `issue` | 无驱动、未知、故障、过热的硬件 |
| `health` | `hlt`, `check` | 汇总健康状态 |
| `monitor` | `focus`, `target` | 跟踪应用/窗口/进程及其子进程，附带系统与硬件摘要 |
| `app` | `apps`, `ps`, `task` | 应用、进程、窗口实时检查 |
| `explain` | `why`, `inspect`, `diagnose` | 解释问题代码或子项并给出排查命令 |
| `serve` | `srv` | 启动 JSON API 和仪表盘 |
| `ui` | `gui`, `win` | 打开一个或多个仪表盘窗口 |
| `watch` | `mon` | 终端内定时刷新 |
| `export` | `exp` | 写入报告文件 |
| `caps` | `features` | 当前平台能力和信息域 |
| `config` | `cfg` | 查看或初始化配置 |
| `version` | `ver` | 版本 |
| `help` | `h`, `?` | 帮助 |
| `selftest` | `test` | 内部自检 |
| `license` | `lic` | MIT 许可证 |

### 主要参数（大写，信息域）

| 字母 | 信息域 | 内容 |
| --- | --- | --- |
| `A` | all | 所有信息域 |
| `S` | system | 系统、固件、主板 |
| `C` | cpu | 处理器 |
| `M` | memory | 内存与交换 |
| `G` | gpu | 显卡 |
| `D` | disk | 块设备与文件系统 |
| `N` | network | 网络接口与地址 |
| `V` | display | 显示器与连接器 |
| `T` | sensor | 温度、风扇、电压、功耗 |
| `B` | battery | 电源与电池 |
| `E` | device | PCI/USB/平台/ACPI 设备 |
| `R` | driver | 驱动与模块 |
| `W` | app | 应用、进程、窗口 |
| `P` | problem | 问题清单 |
| `H` | health | 健康汇总 |

### 次要参数（小写，输出与行为）

| 参数 | 作用 |
| --- | --- |
| `j` | JSON |
| `c` | CSV |
| `m` | Markdown |
| `h` | HTML |
| `t` | 彩色终端表格（默认） |
| `p` | 纯文本，无颜色 |
| `b` | 简短 |
| `d` | 详细 |
| `a` | 全部细节 |
| `n` | 关闭颜色 |
| `q` | 安静模式（隐藏标题和备注） |
| `v` | 详细诊断 |
| `w` | 监听/定时模式（配合 `--lock` 可锁定焦点） |
| `s` | 严格隐私模式 |
| `r` | 显示原始标识符（显式覆盖隐私规则） |

### 子项、目标与锁定

子项把大类收窄到一两列/几行；目标参数选择进程或窗口；`--lock` 锁定焦点并周期刷新。

```bash
mi cpu usage                 # 只看使用率和平均负载
mi cpu usage freq            # 多个子项可组合
mi cpu --item cpu.cache      # 限定形式，避免重名
mi display fps               # 刷新率（FPS 类信息）
mi device pci                # 只显示 PCI 设备
mi problem warning           # 只看警告
mi app                       # 当前用户进程 + 窗口
mi app --process firefox cpu -lock2
mi app --window YouTube --item app.window -lock1
mi app --pid 1234 --lang both -j
mi sensor temp fan           # 温度和风扇
```

- 裸子项名只在当前信息域唯一时可用；重名时用 `信息域.子项`，例如 `cpu.usage`。
- 目标参数取并集：`--pid 123 --process firefox` 会显示 PID 123 和匹配 Firefox 的进程。
- `--lock` 隐含 `--watch`；`-lock2` / `-k2` 等价于 `--lock=2`。非交互终端会报错。
- 子项会同时过滤文本表格和 JSON 的行数据；JSON 保留稳定字段，并在 `items` 中列出焦点。
- `--lang auto|en|zh|both` 控制输出标签；帮助始终中英双语。

### 选项

| 选项 | 说明 |
| --- | --- |
| `-h, --help` | 帮助；放在命令后显示该命令帮助 |
| `-V, --version` | 版本 |
| `-j, --json` | JSON |
| `-c, --csv` | CSV |
| `-m, --markdown` | Markdown |
| `--html` | HTML |
| `--format <name>` | text、plain、json、csv、markdown、html |
| `--level <name>` | brief、normal、detail、all |
| `--item, -I <name>` | 选择子项，可重复；如 `cpu.usage` |
| `--pid <pid>` | 按 PID 选择进程，可逗号分隔 |
| `--process <name>` | 按进程名/命令选择 |
| `--window <text>` | 按窗口标题/类选择 |
| `--application <name>` | 按应用名选择 |
| `--lock[=N]`, `-lockN` | 锁定焦点并每 N 秒刷新，隐含 watch |
| `--lang <mode>` | `auto`、`en`、`zh`、`both` |
| `--sections <list>` | 按名称或字母选择信息域 |
| `--privacy <mode>` | `standard` 或 `strict` |
| `--color <mode>` | `auto`、`always`、`never` |
| `--device-limit <n>` | 设备清单上限（1-100000） |
| `--cpu-sample-ms <n>` | CPU 使用率采样窗口（0-2000） |
| `--cache-ttl <ms>` | 服务端报告缓存 TTL（0-60000） |
| `--rate-limit <n>` | 每 IP 每分钟请求数 |
| `-b, --bind <ip>` | 监听地址，默认 `127.0.0.1` |
| `-p, --port <port>` | 端口，默认 `8787`；`0` 表示随机空闲端口 |
| `-t, --token <token>` | API token；非回环地址必须提供或自动生成 |
| `--allow-origin <origin>` | 明确的 CORS 来源（不能是 `*`） |
| `-i, --refresh <seconds>` | watch/UI 刷新间隔；`0` 关闭 UI 自动刷新 |
| `-f, --filter <text>` | 过滤设备、驱动、问题、进程/窗口行 |
| `-L, --limit <n>` | 限制设备/进程清单条数 |
| `-o, --output <path>` | 写入文件；按扩展名推断格式 |
| `--panel <name>` | 指定 UI 面板，可重复 |
| `--window-size <WxH>` | UI 窗口尺寸 |
| `--title <text>` | 窗口标题提示 |
| `--app / --no-app` | 尝试使用 Chromium 系应用窗口 |
| `--open / --no-open` | serve/ui 是否打开浏览器 |
| `--init` | 写入默认配置 |
| `--force` | 覆盖已有配置 |
| `--config <path>` | 指定配置文件 |
| `--no-config` | 忽略配置文件 |
| `--compact` | 紧凑 JSON |
| `--strict` | 严格隐私：主动遮蔽标识符、路径和窗口标题 |
| `--reveal` | 兼容参数；默认已是完整值 |
| `-n, --no-color` | 关闭 ANSI 颜色 |
| `-q, --quiet` | 安静模式 |
| `-v, --verbose` | 详细诊断 |
| `-w, --watch` | 定时刷新 |

注意：`-b`（带短横线）是 bind，`b`（小写位置参数）是 brief；`-p` 是 port，`p` 是 plain。

### 示例

```bash
mi                          # 编号菜单（01-20）
mi 01                       # 系统即时信息
mi 0101                     # 主机名
mi hostname                 # 主机名（英文参数）
mi 20                       # 完整报告（等同 mi all）
mi summary                  # 简短总览
mi monitor steam            # 目标 + 全部子进程 + 硬件摘要
mi monitor steam -lock1     # 每 1 秒刷新
mi monitor --window YouTube --children direct
mi monitor --pid 15723 --depth 2 -lock1
mi system                   # 系统与固件
mi cpu dj                   # CPU 详细 + JSON
mi all A -j                 # 完整 JSON
mi all SCM                  # 只看系统、CPU、内存
mi device a                 # 所有设备（含平台/ACPI）
mi device --filter usb      # 只看 USB 相关行
mi problem -j               # 机器可读的问题列表
mi watch disk -i 2          # 每 2 秒刷新磁盘
mi serve -p 8787            # API + 仪表盘
mi ui --panel cpu --panel device
mi export -o report.json    # 从扩展名推断 JSON
mi --sections cpu,memory -j # 长选项选择信息域
mi hostname                 # 0101 主机名
mi windows                  # 17 窗口
mi 1602 -lock2              # 进程 CPU，锁定刷新
```

## 问题排查

`mi problem` 列出问题；`-d` 增加“排查”表；`mi explain <code>` 给出原因、只读排查命令和当前实例：

```bash
mi problem
mi problem -d
mi problem -f pci.no_driver -d
mi explain pci.no_driver
mi explain kernel.tainted
```

问题代码示例：`pci.no_driver`、`pci.unrecognised`、`pci.aer_errors`、
`thermal.high`、`disk.health`、`battery.degraded`、`network.errors`。
所有命令都是只读的；需要 root 的命令会在帮助中保留 `sudo` 提示，是否执行由用户决定。

## 输出格式

`mi all -j` 输出稳定的 `mi.report/v1` JSON；裸 `mi -j` 输出编号菜单的 `mi.menu/v1` JSON。示例（所有值均为占位示例）：

```json
{
  "schema": "mi.report/v1",
  "schema_version": 1,
  "generated_at": "2026-01-01T00:00:00Z",
  "platform": {
    "family": "linux",
    "os": "linux",
    "arch": "x86_64",
    "backend": "sysfs-procfs"
  },
  "privacy": "standard",
  "level": "normal",
  "sections": ["system", "cpu", "problem"],
  "system": {
    "hostname": "workstation",
    "name": "Example Linux",
    "kernel": "6.x",
    "firmware": {"kind": "UEFI", "vendor": "Example"},
    "board": {"vendor": "Example", "name": "Example Board"}
  },
  "cpu": {
    "model": "Example CPU",
    "vendor": "Example",
    "architecture": "x86_64",
    "physical_cores": 4,
    "logical_cores": 8
  },
  "problems": [
    {
      "code": "pci.no_driver",
      "severity": "warning",
      "title": "Example device has no driver bound",
      "device": "pci:0000:00:00.0"
    }
  ]
}
```

完整字段见 [docs/api.md](docs/api.md)。JSON 不受文本渲染的表格截断影响；设备/进程清单上限由
`--limit` 控制，默认 100000（完整显示）。

## HTTP API 与仪表盘

```bash
mi serve                    # http://127.0.0.1:8787/
mi serve -p 9000 --open     # 启动后打开浏览器
mi ui                       # 打开总览窗口
mi ui --panel cpu --panel device
```

主要端点：

| 端点 | 说明 |
| --- | --- |
| `GET /api/v1/report` | 完整或按 `sections` 过滤的报告 |
| `GET /api/v1/<section>` | 单个信息域，例如 `/api/v1/cpu` |
| `GET /api/v1/metrics` | Prometheus 文本指标 |
| `GET /api/v1` | 端点与平台能力索引 |
| `GET /healthz` | 存活检查 |
| `GET /` | 仪表盘 |

查询参数：`sections=cpu,memory`、`level=brief`、`compact=1`。API 只读，没有 POST。

安全默认值：

- 只监听 `127.0.0.1`；绑定非回环地址时自动生成 token（除非传入 `--token` 或 `MI_API_TOKEN`）。
- token 通过 `X-API-Token` 请求头或 `?token=` 传递；token 从不写入配置文件。
- 校验 Host 与 Origin，CORS 必须显式配置，且禁止 `*`。
- 每 IP 每分钟限流（默认 120 次），最多 8 个并发连接，请求头上限 16 KiB。
- 返回严格 CSP、`X-Content-Type-Options`、`Referrer-Policy`、`X-Frame-Options` 等响应头。
- 静态 UI 和 `/healthz` 不需要 token；数据接口需要。

## 安全与隐私

默认策略（`standard`）：

| 值 | 默认 | `--strict` | `--reveal` |
| --- | --- | --- | --- |
| 序列号、UUID | 完整 | 隐藏 | 完整 |
| MAC 地址 | 完整 | 隐藏 | 完整 |
| 主机名 | 完整 | 隐藏 | 完整 |
| IP 地址 | 完整 | 隐藏 | 完整 |
| 家目录路径 | 完整 | 隐藏用户名 | 完整 |
| Windows PnP 实例路径 | 完整 | 截断 | 完整 |
| 进程所属用户 | 完整用户名 | 掩码 | 完整 |
| 进程命令 | 完整参数 | 掩码 | 完整 |
| 窗口标题 | 完整 | 掩码 | 完整 |

- **默认完整显示**：本机系统、硬件、网络、进程和窗口信息不做遮蔽；这是“完全掌握权”的默认行为。
- `--strict` 是分享/上传报告前的显式遮蔽开关；`--reveal` 保留用于兼容。
- 不收集邮箱、Wi-Fi SSID、域名、浏览器历史、剪贴板、按键或进程环境变量。
- 默认完整数据只保存在本机；`serve` 绑定非回环地址时必须使用 token，并建议放在 TLS 反向代理后。
- 程序不发起任何出站网络请求，不上传遥测。
- 运行时只调用固定、只读的本地辅助程序：Linux/Android/OpenHarmony 的 `df` 和 `ip`（IPv4 地址；`ip` 缺失时回退到 `/proc`），Linux 的 `hyprctl`/`wmctrl`（窗口枚举，可选），Android 的 `getprop`/`wm`，OpenHarmony 的 `param`，Windows 的 PowerShell（固定编码脚本）。不经过 shell，不拼接用户输入。
- 默认完整值已经可见；`--reveal` 仍会在 stderr 提示，并让报告中的 `privacy` 字段变为 `revealed`。
- `--strict` 会遮蔽标识符、路径、进程命令和窗口标题，适合对外分享。
- 发现安全问题请按 [SECURITY.md](SECURITY.md) 私下报告。

## 跨平台构建

已验证交叉检查的目标：

| 目标 | 命令 |
| --- | --- |
| Linux x86_64 | `cargo build --release` |
| Windows x86_64 | `cargo build --target x86_64-pc-windows-gnu` |
| Android aarch64 | `cargo build --target aarch64-linux-android` |
| OpenHarmony aarch64 | `cargo build --target aarch64-unknown-linux-ohos` |

安装目标：

```bash
rustup target add x86_64-pc-windows-gnu
rustup target add aarch64-linux-android
rustup target add aarch64-unknown-linux-ohos
cargo check --workspace --all-targets --target aarch64-unknown-linux-ohos
```

实际链接 Android/OpenHarmony 二进制时，需要在本地配置 NDK/SDK 的 linker；项目不提交任何机器相关路径。
Windows 建议使用 MSVC 或 mingw-w64；只有一个 `getrandom` 目标依赖，没有 C 库依赖。

## 架构

```text
crates/
  mi-core/                 数据模型、采集引擎、渲染
    src/model.rs           稳定的 Report 结构
    src/engine.rs          请求编排、行级子项过滤与排序
    src/items.rs           中英双子项注册表与聚焦选择
    src/lang.rs            auto/en/zh/both 标签翻译
    src/diagnostics.rs     问题代码排查指南
    src/collectors/        Collector trait、平台注册表
      linux/               /proc、/sys、EDID、df、ip、hyprctl/wmctrl、getprop/param
      windows/             固定 PowerShell/CIM 查询与映射
      fallback.rs          其他平台的最小报告
    src/render/            text / JSON / CSV / Markdown / HTML
  mi-cli/                  mi 二进制、参数、配置、帮助、HTTP 服务、浏览器启动
    src/args.rs            语法、子项、目标与 lock
    src/help.rs            双语/组合帮助与 explain
    web/                   无构建步骤的仪表盘资源
docs/                      命令、API、架构、平台与隐私文档
scripts/                   冒烟测试、隐私扫描、更新脚本
packaging/systemd/         systemd 用户服务示例
```

`Collector` trait 只暴露 `id`、`sections` 和 `collect`；平台注册表在编译期选择。
同一次报告内，`Context` 提供类型安全的缓存，避免重复读取 PCI/USB/挂载表。采集器 panic
会被隔离成报告备注，不会拖垮其余信息域。

设计选择：

- **Rust**：无 GC、单个二进制、内存安全，能直接定义 Android/OpenHarmony 目标。
- **无异步运行时**：HTTP 服务使用标准库线程和固定上限；CLI 一次性运行。
- **不把 DB 绑定进项目**：PCI/USB 名称优先读取系统 `pci.ids`/`usb.ids`；没有数据库时显示原始 ID，而不是把缺失数据库误报成硬件问题。
- **JSON 优先**：所有格式都从同一份 `Report` 派生，API 与 CLI 一致。

## 测试与质量

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/privacy-scan.sh
bash scripts/smoke.sh
bash -n install.sh scripts/*.sh
node --check crates/mi-cli/web/app.js
```

CI 会在 Ubuntu 上运行格式检查、Clippy 和测试，在 Windows 上运行测试，并交叉检查 Windows/Android/OpenHarmony 目标。
测试环境不包含任何真实主机或用户数据。

## 已知限制

- Linux 的设备友好名称依赖发行版的 `pci.ids`/`usb.ids`；缺失时仍会显示原始 ID，并标记“未识别”。
- Android/OpenHarmony 的 `/sys` 访问受 SELinux/沙箱限制，部分字段会缺失；程序会优雅降级并写入备注。
- Windows 需要 Windows PowerShell 5.1+ 与可用的 CIM/WMI；精简镜像可能缺少部分类。
- Linux 的 SMART、NVMe 健康日志、部分风扇/电压需要 root 或额外工具，项目默认不调用需要特权的接口。
- NVIDIA 显卡的显存占用/温度/利用率在不少系统上不通过 `/sys` 暴露，因此可能为空；绝不通过外部命令猜测。
- 应用检查默认完整显示进程用户名、完整命令和窗口标题；`--strict` 会主动遮蔽这些值。
- 窗口枚举依赖 Hyprland 的 `hyprctl` 或 X11 的 `wmctrl`；都没有时只显示进程。
- 子项过滤对文本/CSV/Markdown/HTML 是字段级；JSON 保持稳定字段集，只过滤行级列表并在 `items` 记录焦点。
- 不采集 Wi-Fi SSID、域名、浏览器历史、剪贴板、键盘输入等敏感内容。
- 仪表盘是浏览器窗口（Chromium 系可伪装成应用窗口），不是原生 GUI 工具包；远程访问应放在 TLS 反向代理后。

## 许可

MIT，见 [LICENSE](LICENSE)。Copyright (c) 2026 my-info contributors。

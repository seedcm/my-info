# Privacy and data handling / 隐私与数据处理

## 中文说明

### 原则

1. 只采集描述本机所需的数据。
2. **默认完整显示**本机信息，让所有者完全掌握；`--strict` 是主动遮蔽开关。
3. 不上传任何数据，无遥测、无更新检查、无远程查询。
4. API 默认只监听回环地址；非回环必须认证。
5. 仓库不包含真实主机/用户数据，示例和测试数据均为文档地址。

### 采集范围

- 操作系统、固件、主板、机箱、运行时间、时区。
- CPU 型号、拓扑、频率、缓存、特性。
- 内存/交换、内存条（平台暴露时）。
- 显卡、驱动、显存、温度/利用率（内核暴露时）。
- 磁盘型号、容量、总线、健康、文件系统用量。
- 网卡名称、链路、速率、计数、本地 IP、MAC。
- 显示器型号、EDID、分辨率、刷新率、序列号。
- 温度、风扇、电压、电流、功率。
- 电池状态、电量、健康、功率、循环、型号、序列号。
- PCI/USB/平台/ACPI 设备 ID、类、驱动绑定、错误计数、modalias、序列号。
- 问题：无驱动、未知 ID、温度、磁盘、电池、网络、内核。
- 应用：PID、进程名、用户、CPU/内存/线程/启动时间、完整命令、窗口标题/类/几何。

### 不采集

- 家目录内容、shell 历史、环境变量、进程环境块、剪贴板、按键、浏览器历史、文档内容。
- 邮箱、域名、Wi-Fi SSID、浏览器数据（除非明确作为普通文本出现）。
- `/proc`、`/sys`、配置路径和用户指定输出文件之外的文件。
- 密码哈希、SSH 私钥、token 或其他应用凭据。
- 公网 IP（不联系外部服务）。
- 内核地址或模块加载地址（只用模块名/版本）。

### 默认、严格与显示

| 值 | standard（默认） | strict | reveal |
| --- | --- | --- | --- |
| 磁盘/USB/EDID/电池序列号 | 完整 | 隐藏 | 完整 |
| UUID | 完整 | 隐藏 | 完整 |
| MAC | 完整 | 隐藏 | 完整 |
| 主机名 | 完整 | 隐藏 | 完整 |
| IPv4/IPv6 | 完整 | 隐藏 | 完整 |
| 家目录组件 | 完整 | 隐藏 | 完整 |
| 进程用户 | 完整用户名 | 隐藏 | 完整 |
| 进程命令 | 完整参数 | 隐藏 | 完整 |
| 窗口标题 | 完整 | 隐藏 | 完整 |
| Windows PnP 实例 | 完整 | 截断 | 完整 |
| 设备型号/驱动/温度 | 显示 | 显示 | 显示 |

- 默认完整数据仅本地可见；分享报告前建议使用 `--strict`。
- `--reveal` 为兼容参数；默认已是完整值。
- 导出文件在 Unix 上权限为 `0600`。
- 服务端在采集时应用同一策略；所有 API 格式一致。

## English

## Principles

1. Collect only what is needed to describe the machine.
2. Show complete local values by default so the owner has full control; `--strict` is an explicit masking switch for sharing.
3. Never send data anywhere. There is no telemetry, update check or remote lookup.
4. Keep the API local by default and require authentication when it is not.
5. Keep the repository free of real host/user data, including examples and test fixtures.

## What is collected

- OS and firmware version, board and chassis model, uptime, timezone.
- CPU model, vendor, topology, frequencies, caches, selected feature flags.
- RAM/swap totals and (where available) memory module model/speed/capacity.
- GPU model, driver version, VRAM, temperature/utilization when the kernel exposes them.
- Disk model, size, bus type, health and filesystem usage.
- Network interface names, link state, speed, counters, local IP addresses and MAC.
- Monitor make/model, EDID size, resolution, refresh rate and serial.
- Temperatures, fans, voltages, current and power from hwmon/thermal.
- Battery status, charge, health, power, cycles, model and serial.
- PCI/USB/platform/ACPI inventory: IDs, class, driver binding, error counters, modalias,
  serials and Windows PnP instance paths.
- Problems derived from the above, such as missing drivers, unknown IDs, thermal thresholds,
  low disk space and battery degradation.
- App inspection: PID, process name, owner UID/user name, CPU time/usage, memory, threads,
  start time, full command line, window title/class and geometry.

## What is not collected

- Home directory contents, shell history, environment secrets, process environment blocks,
  clipboard, keystrokes, browser history and document contents. Process owner names are read
  only for the app inspector.
- E-mail addresses, domains, Wi-Fi SSIDs, browser data.
- Files outside `/proc`, `/sys`, the fixed config location and the user-selected output path.
- Password hashes, SSH keys, tokens or credentials from other applications.
- Public IP addresses (no external service is contacted).
- Kernel addresses or module load addresses (only module names/versions are used).

## Redaction matrix

| Value | standard (default) | strict | reveal |
| --- | --- | --- | --- |
| Disk/USB/EDID/battery serials | shown | hidden | shown |
| UUIDs | shown | hidden | shown |
| MAC address | shown | hidden | shown |
| Hostname | shown | hidden | shown |
| IPv4/IPv6 | shown | hidden | shown |
| Home directory component | shown | hidden | shown |
| Process owner | user name | `<redacted>` | user name |
| Process command | full command line | `<redacted>` | full command line |
| Window title | shown | `<redacted>` | shown |
| Window class / app | shown | shown | shown |
| Windows PnP instance segment | shown | truncated | shown |
| Device model/product names | shown | shown | shown |
| Driver/module names | shown | shown | shown |
| Temperatures/usage/health | shown | shown | shown |

Device model names are hardware facts, not personal identifiers. They are required for the
inventory to be useful. Serial numbers and instance paths are the identifying values.

## Enforcement

- App collectors use `Privacy::text`/`path` for titles and commands; standard mode keeps
  complete values, while strict mode redacts them.
- Collectors call `Privacy::serial`, `mac`, `hostname`, `ip`, `path` and `device_id` at the
  point where values enter the report. Rendering cannot accidentally re-expose raw values.
- The report's `privacy` field is `standard`, `strict` or `revealed` so consumers can tell
  what they received.
- `--reveal` is a compatibility switch; values are already complete in standard mode. It is
  rejected together with `--strict`.
- The config file has no `reveal` switch and no token; both are CLI/env-only, so cloning a
  config cannot silently weaken privacy.
- The server applies the policy once during collection; all API formats use the same report.
- Export files are written with mode `0600` on Unix.

## Server and API

- Loopback bind by default. A non-loopback bind requires a token; a supplied token must be
  at least 16 characters, and if none is supplied a 48-character random token is generated
  and printed once.
- Token comparison is constant-time. Tokens are accepted through `X-API-Token` or `?token=`.
- Host validation mitigates DNS rebinding on loopback binds. Origin validation and explicit
  CORS prevent arbitrary web pages from reading the API.
- Fixed-window rate limiting, bounded concurrency, header/time limits and no request bodies.
- Strict CSP and related response headers; the dashboard uses `textContent` for all report
  values (no HTML injection) and strips the token from the address bar after loading it from
  the fragment.
- The in-memory cache is not persisted. No access log is written by default; verbose logs
  contain only the path, never the query/token.
- The server speaks HTTP only. Remote access should be placed behind a TLS reverse proxy.

## Repository hygiene

- Examples use documentation-only addresses (`192.0.2.0/24`, `198.51.100.0/24`,
  `203.0.113.0/24`), locally administered MACs (`02:00:00:00:00:xx`) and
  `<redacted>` serials.
- No screenshots or fixtures from a real machine are committed.
- `scripts/privacy-scan.sh` collects the current hostname, user name, e-mail, DMI serials,
  MACs and local IPs at runtime and fails if any appears in a tracked file. It never prints
  the sensitive value itself.
- CI runs the static privacy scan on every change.

## Threat model

In scope:

- A local user accidentally sharing a report/export containing identifiers → complete
  local data is default; use `--strict` before sharing.
- A malicious web page in the same browser trying to read the API → Origin/CORS checks, Host
  validation, loopback default and token.
- Another device on the LAN accessing the API → non-loopback bind requires a token and rate
  limiting.
- A malformed HTTP request → size/time limits, fixed routing, no body parsing.
- A panic in one collector → isolated, other sections continue.

Out of scope:

- A local attacker with the same OS privileges as the user running `mi`.
- A compromised browser, OS, or toolchain.
- Side-channel attacks on the host.
- Confidentiality of the data after the user exports a standard (complete) report.
- TLS termination (use a reverse proxy).

## Reporting

Please report privacy or security issues privately as described in
[SECURITY.md](../SECURITY.md). Do not attach real reports or serial numbers to public issues.

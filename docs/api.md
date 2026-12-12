# HTTP API / HTTP 接口

## 中文说明

接口只读，默认只监听回环地址，返回 `mi.report/v1` JSON；CLI 和 API 使用同一采集引擎。

### 启动与认证

```bash
mi serve
mi serve -p 9000 --open
mi serve -b 0.0.0.0 --token 足够长的随机值
mi serve --allow-origin https://example.com
```

- 非回环绑定必须提供至少 16 字符 token；未提供时自动生成 48 位十六进制 token 并只打印一次。
- token 可放 `X-API-Token` 头（推荐）或 `?token=` 查询参数；配置文件不保存 token。
- 静态 UI 和 `/healthz` 不需要 token；数据接口需要。
- 远程访问建议放在 TLS 反向代理后；服务本身是明文 HTTP。

### 端点

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/healthz` | 纯文本 `ok` 存活检查 |
| GET | `/api/v1` | 服务元数据与端点列表 |
| GET | `/api/v1/report` | 报告；支持 `sections`、`level`、`items`、`compact` 和目标参数 |
| GET | `/api/v1/<section>` | 单个信息域：system、cpu、memory、gpu、disk、network、display、sensor、battery、device、driver、app、problem、health |
| GET | `/api/v1/metrics` | Prometheus 指标 |
| GET | `/` | 仪表盘 HTML |
| GET | `/app.js`、`/style.css`、`/favicon.svg` | 静态资源 |

支持 HEAD；其他方法返回 405；OPTIONS 用于 CORS 预检。

### 查询参数

| 参数 | 值 | 默认 |
| --- | --- | --- |
| `sections` | 逗号分隔名称或字母，如 `system,cpu`、`SC` | 全部 |
| `level` | brief、normal、detail、all | normal |
| `items` | 子项键，如 `cpu.usage`、`device.pci` | 无 |
| `pid` | 进程 ID，可逗号分隔 | 无 |
| `process` | 进程名/命令子串 | 无 |
| `window` | 窗口标题/类子串 | 无 |
| `application` | 应用名子串 | 无 |
| `compact` | `1`、`true`、`yes` | 美化 JSON |

未知信息域、级别或子项返回 400。目标参数取并集；子项过滤行级数据，JSON 保留稳定字段集，
并在 `items` 中记录焦点。

### 报告字段

顶层：`schema`、`schema_version`、`generated_at`、`platform`、`privacy`、`level`、
`sections`、`items`、`notes`、`system`、`cpu`、`memory`、`gpus`、`disks`、
`networks`、`displays`、`sensors`、`battery`、`devices`、`drivers`、`processes`、
`windows`、`problems`、`health`。空的可选段会省略。

- CPU：型号、厂商、架构、物理/逻辑核心、插槽、频率、使用率、负载、缓存、特性、微码、核心表。
- 内存：总量、可用、已用、缓存、缓冲、交换、内存条、NUMA。
- 磁盘：设备、型号、序列号、容量、类型、传输、可移动/只读、健康、挂载点。
- 网络：接口、MAC、状态、类型、MTU、速率、双工、驱动、IPv4/IPv6、网关、计数、无线。
- 显示：接口、状态、厂商、型号、序列号、年份/周、尺寸、分辨率、刷新率。
- 传感器：类型、名称、芯片、值、单位、最小/最大/临界、来源。
- 设备/驱动：ID、总线、地址、名称、厂商/设备 ID、类、驱动、状态、错误、序列号、属性。
- 进程：PID、名称、应用、用户、状态、CPU、CPU 时间、内存、虚拟内存、线程、启动时间、完整命令、窗口数。
- 窗口：ID、标题、类、应用、PID、工作区、显示器、几何位置、刷新率、焦点/映射/隐藏。
- 问题：代码、严重级别、标题、详情、设备、来源、`inspect[]` 排查命令。
- 健康：状态、问题数、警告、严重、检查项。

**默认完整显示**本机序列号、UUID、主机名、MAC、IP、进程用户名/命令和窗口标题；
`--strict` 或服务端严格模式会主动遮蔽。远程 API 应放在反向代理和访问控制后。

### UI 参数

| 参数 | 说明 |
| --- | --- |
| `panel` | overview、system、cpu、memory、gpu、disk、network、display、sensor、battery、device、driver、app、problem、health |
| `mode=window` | 隐藏导航，只显示单面板 |
| `refresh` | 秒数；0 关闭自动刷新 |
| `title` | 窗口标题 |
| `lang` | en、zh、both；仪表盘标签语言，默认 both |
| `pid/process/window/application` | 应用目标过滤 |
| `#token=...` | fragment token；存入 sessionStorage 后从地址栏移除 |

### 状态码与安全

200 成功，204 预检，400 参数错误，401 token 缺失/无效，403 Origin 不允许，404 未知路径，
405 方法不允许，408 超时，414 URI 过长，421 Host 无效，429 限流，431 请求头过大，
500 内部错误，503 并发连接过多。错误体为 `{"error":"..."}`。

安全行为：默认回环、非回环 token、Host/Origin 校验、禁止通配 CORS、固定窗口限流、
8 个并发连接、10 秒请求超时、16 KiB 请求头上限、无请求体、CSP 等安全头、常量时间 token、
内存缓存、无出站请求。默认完整值仅本地可见；分享报告请使用 `--strict`。

## English

The API is read-only, local by default and returns `mi.report/v1` JSON. Every response is
generated from the same collection engine used by the CLI.

## Start

```bash
mi serve                       # http://127.0.0.1:8787/
mi serve -p 9000 --open
mi serve -b 0.0.0.0 --token long-random-value
mi serve --allow-origin https://example.com
```

If the bind address is not loopback and no token is supplied, a 48-character token is
generated and printed once. The token is not written to any file. For remote access, put a
TLS reverse proxy in front of the server; the server itself speaks plain HTTP.

## Authentication

Send the token in one of two ways:

```bash
curl -H "X-API-Token: TOKEN" http://127.0.0.1:8787/api/v1/cpu
curl "http://127.0.0.1:8787/api/v1/cpu?token=TOKEN"
```

- `X-API-Token` is preferred.
- The query parameter exists for simple integrations; avoid it in URLs that are logged.
- Static UI files and `/healthz` do not require a token.
- Missing or invalid tokens return `401` with `{"error":"missing or invalid API token"}`.
- A user-supplied token for a non-loopback bind must be at least 16 characters. Generated tokens are 48 hex characters.

## Endpoints

| Method | Path | Description |
| --- | --- | --- |
| GET | `/healthz` | `ok` plain-text liveness probe |
| GET | `/api/v1` | Service metadata and endpoint list |
| GET | `/api/v1/report` | Report; supports `sections`, `level`, `compact` |
| GET | `/api/v1/<section>` | One section (system, cpu, memory, gpu, disk, network, display, sensor, battery, device, driver, app, problem, health) |
| GET | `/api/v1/metrics` | Prometheus exposition text |
| GET | `/` | Dashboard HTML |
| GET | `/app.js`, `/style.css`, `/favicon.svg` | Static UI assets |

HEAD is supported. Other methods return `405`. OPTIONS is used for CORS preflight.

### Query parameters

| Parameter | Values | Default |
| --- | --- | --- |
| `sections` | comma-separated names or letters, e.g. `system,cpu` or `SC` | all |
| `level` | `brief`, `normal`, `detail`, `all` | `normal` |
| `compact` | `1`, `true`, `yes` | pretty JSON |
| `items` | comma-separated sub-item keys, e.g. `cpu.usage` or `device.pci` | none |
| `pid` | process ID(s), comma-separated | none |
| `process` | process name/command substring | none |
| `window` | window title/class substring | none |
| `application` | application name substring | none |

Unknown sections, levels or items return `400`. Item selection filters row-level data and lists
the focus in `items`; JSON keeps its stable field set.

### Examples

```bash
curl -s "http://127.0.0.1:8787/api/v1/report?sections=cpu,memory&level=detail&compact=1"
curl -s http://127.0.0.1:8787/api/v1/problem
curl -s "http://127.0.0.1:8787/api/v1/app?process=firefox&compact=1"
curl -s "http://127.0.0.1:8787/api/v1/device?items=device.pci&compact=1"
curl -s -H "X-API-Token: TOKEN" http://127.0.0.1:8787/api/v1/report?sections=all
curl -s http://127.0.0.1:8787/api/v1/metrics
```

## Report structure

Top-level fields:

| Field | Type | Meaning |
| --- | --- | --- |
| `schema` | string | `mi.report/v1` |
| `schema_version` | integer | `1` |
| `generated_at` | string | UTC ISO-8601 |
| `platform` | object | family, os, arch, backend, capabilities |
| `privacy` | string | `standard`, `strict` or `revealed` |
| `level` | string | requested detail level |
| `sections` | string[] | requested sections |
| `items` | string[] | focused sub-items, when requested |
| `notes` | string[] | limitations and collection notes |
| `system` | object? | OS, firmware, board, chassis |
| `cpu` | object? | processor details |
| `memory` | object? | memory and swap |
| `gpus` | array | graphics adapters |
| `disks` | array | block devices and mounts |
| `networks` | array | interfaces |
| `displays` | array | connectors |
| `sensors` | array | readings |
| `battery` | object? | AC state and batteries |
| `devices` | array | PCI/USB/platform/ACPI inventory |
| `drivers` | array | modules and drivers |
| `processes` | array | selected processes, CPU/memory/command, `parent_pid`/`depth` in a target tree |
| `monitor` | object | focused monitor metadata: `targets`, `roots`, `children` |
| `windows` | array | selected windows, title/class/geometry |
| `problems` | array | findings |
| `health` | object? | aggregated checks |

Empty optional sections are omitted from JSON.

### Common objects

CPU: `model`, `vendor`, `architecture`, `physical_cores`, `logical_cores`, `sockets`,
`max_mhz`, `current_mhz[]`, `usage_percent`, `load_average[]`, `cache[]`, `features[]`,
`microcode`, `cores[]`.

Memory: `total_bytes`, `available_bytes`, `free_bytes`, `used_bytes`, `cached_bytes`,
`buffers_bytes`, `percent_used`, `swap_total_bytes`, `swap_free_bytes`, `swap_used_bytes`,
`modules[]`, `numa[]`.

GPU: `id`, `vendor`, `vendor_id`, `device_id`, `model`, `driver`, `driver_version`,
`memory_total_bytes`, `memory_used_bytes`, `temperature_c`, `utilization_percent`,
`resolution`, `status`, `identified`.

Disk: `name`, `model`, `serial`, `size_bytes`, `kind`, `transport`, `removable`,
`read_only`, `rotational`, `health`, `device`, `mountpoints[]`. A mount has `mount_point`,
`source`, `fs_type`, `total_bytes`, `free_bytes`, `used_bytes`, `percent_used`, `read_only`.

Network: `name`, `mac`, `state`, `kind`, `mtu`, `speed_mbps`, `duplex`, `driver`,
`ipv4[]`, `ipv6[]`, `gateway[]`, `rx_bytes`, `tx_bytes`, `rx_errors`, `tx_errors`,
`rx_dropped`, `tx_dropped`, `wireless`.

Display: `connector`, `status`, `enabled`, `manufacturer`, `model`, `serial`, `year`,
`week`, `width_cm`, `height_cm`, `resolution`, `refresh_hz`.

Sensor: `kind`, `name`, `chip`, `value`, `unit`, `min`, `max`, `crit`, `source`.

Device: `id`, `bus`, `address`, `name`, `vendor`, `vendor_id`, `device_id`, `class`,
`class_id`, `driver`, `driver_version`, `status`, `error`, `serial`, `modalias`,
`identified`, `properties`.

Driver: `name`, `kind`, `version`, `vendor`, `devices`, `loaded`.

Process: `pid`, `name`, `application`, `user`, `state`, `cpu_percent`, `cpu_time_ms`,
`parent_pid`, `depth` (tree order), `memory_bytes`, `virtual_bytes`, `threads`, `started_at`, `command`, `window_count`.
`cpu_percent` is sampled over `--cpu-sample-ms`; with `0` it is omitted.

Window: `id`, `title`, `class`, `application`, `pid`, `workspace`, `monitor`, `x`, `y`,
`width`, `height`, `refresh_hz`, `focused`, `mapped`, `hidden`. Titles follow privacy mode;
`--strict` redacts them.

Problem: `code`, `severity` (`info`, `warning`, `critical`), `title`, `detail`, `device`,
`source`, `inspect[]` (read-only diagnostic commands).

Health: `status`, `issues`, `warnings`, `criticals`, `checks[]`.

Standard mode returns complete serial numbers, UUIDs, hostnames, MAC addresses, IP addresses,
process commands and window titles. `--strict` on the server masks them; `--reveal` remains
for compatibility.

## Prometheus metrics

`/api/v1/metrics` returns text such as:

```text
# HELP mi_up my-info is running
# TYPE mi_up gauge
mi_up 1
# TYPE mi_cpu_logical_cores gauge
mi_cpu_logical_cores 16
# TYPE mi_cpu_usage_percent gauge
mi_cpu_usage_percent 12.50
# TYPE mi_memory_total_bytes gauge
mi_memory_total_bytes 34359738368
# TYPE mi_memory_available_bytes gauge
mi_memory_available_bytes 17179869184
mi_disk_free_bytes{disk="nvme0n1",mount="/"} 500000000000
mi_disk_used_percent{disk="nvme0n1",mount="/"} 53.20
mi_battery_percent{device="BAT0"} 80.00
# TYPE mi_problem_count gauge
mi_problem_count{severity="warning"} 1
mi_problem_count{severity="critical"} 0
mi_health_status{status="ok"} 1
mi_temperature_celsius{chip="coretemp",sensor="Package id 0"} 45.00
```

Labels are low-cardinality and escaped. No hostname, user name or token is included.
Metrics use the same cache as report requests.

## Status codes

| Code | Meaning |
| --- | --- |
| 200 | success |
| 204 | CORS preflight |
| 400 | bad query parameter |
| 401 | token missing or invalid |
| 403 | Origin not allowed |
| 404 | unknown path |
| 405 | method not allowed |
| 408 | request timeout |
| 414 | request target too long |
| 421 | invalid Host |
| 429 | rate limit exceeded |
| 431 | headers too large |
| 500 | internal error |
| 503 | too many concurrent connections |

Errors are JSON objects: `{"error":"message"}`.

## Security behaviour

- Loopback bind by default; non-loopback requires a token.
- Host header validation on loopback binds (DNS-rebinding mitigation).
- Explicit Origin validation; CORS is opt-in and wildcard origins are rejected.
- Fixed-window per-IP rate limit (default 120/minute), 8 concurrent connections, 10-second
  request timeout, 16 KiB header cap, no request bodies.
- CSP and related headers on every response; static routes are fixed and cannot traverse
  the filesystem.
- Constant-time token comparison.
- Cache entries are in memory only and disappear on exit.
- No outbound network calls, no telemetry.

## UI URLs

The dashboard accepts:

| Parameter | Meaning |
| --- | --- |
| `panel` | overview, system, cpu, memory, gpu, disk, network, display, sensor, battery, device, driver, app, problem, health |
| `pid`, `process`, `window`, `application` | app target filters; forwarded to the API |
| `mode=window` | hide navigation and show one pinned panel |
| `refresh` | seconds, `0` disables auto refresh |
| `title` | window title |
| `lang` | `en`, `zh` or `both`; dashboard label language (default `both`) |
| `#token=...` | fragment token; stored in sessionStorage and removed from the URL |

Examples:

```text
http://127.0.0.1:8787/?panel=cpu&refresh=2
http://127.0.0.1:8787/?panel=device&mode=window&refresh=5
http://127.0.0.1:8787/?panel=problem#token=TOKEN
```

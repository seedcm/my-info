# HTTP API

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
| `processes` | array | selected processes, CPU/memory/command |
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
`memory_bytes`, `virtual_bytes`, `threads`, `started_at`, `command`, `window_count`.
`cpu_percent` is sampled over `--cpu-sample-ms`; with `0` it is omitted.

Window: `id`, `title`, `class`, `application`, `pid`, `workspace`, `monitor`, `x`, `y`,
`width`, `height`, `refresh_hz`, `focused`, `mapped`, `hidden`. Titles follow privacy mode;
`--strict` redacts them.

Problem: `code`, `severity` (`info`, `warning`, `critical`), `title`, `detail`, `device`,
`source`, `inspect[]` (read-only diagnostic commands).

Health: `status`, `issues`, `warnings`, `criticals`, `checks[]`.

Serial numbers, UUIDs, hostnames, MAC tails and Windows instance paths are already masked
inside the report according to the server's privacy policy. `--reveal` on the server is the
only way to return raw identifiers.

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

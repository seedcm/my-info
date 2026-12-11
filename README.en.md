# my-info · system and hardware inventory

[简体中文](README.md) | [English](README.en.md)

[![CI](https://github.com/seedcm/my-info/actions/workflows/ci.yml/badge.svg)](https://github.com/seedcm/my-info/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)

Docs: [commands](docs/commands.md) · [API](docs/api.md) · [architecture](docs/architecture.md) · [platforms](docs/platforms.md) · [privacy](docs/privacy.md)

my-info (the `mi` command) is a cross-platform system and hardware inventory tool. One
command plus a small set of parameters returns the operating system, CPU, memory, GPUs,
disks, network, displays, sensors, battery, PCI/USB/ACPI devices, drivers and a problem
list. Output as a coloured terminal table, JSON, CSV, Markdown or HTML, or serve a
read-only local HTTP API with a dashboard that can open multiple pinned windows.

The command grammar follows the project specification:

```text
default-command (full name or abbreviation) MAIN (uppercase, 1-2 letters) secondary (lowercase, 1-2 letters) -secondary
mi ABCDEFG... abcdefg... -abcdefg...
```

## Highlights

- **Command + parameters**: `mi system`, `mi cpu dj`, `mi all A -j`, `mi device --filter usb` and long options coexist.
- **Real inventory**: operating system and firmware through PCI/USB interfaces with no driver bound; reports missing drivers, unknown IDs, disabled devices, reduced PCIe links, hot sensors, full filesystems and degraded batteries.
- **Five output formats**: coloured text, plain text, JSON, CSV, Markdown and self-contained HTML.
- **Local API**: read-only JSON endpoints, Prometheus metrics, polling-friendly caching; loopback by default.
- **Multiple windows**: `mi ui --panel cpu --panel device` opens pinned dashboard windows; each refreshes only its own data.
- **Privacy first**: serial numbers, UUIDs, hostnames and MAC tails are masked by default; `--strict` also hides IP addresses; `--reveal` is an explicit opt-in.
- **Low overhead**: Linux reads `/proc` and `/sys` directly; a single static binary; no async runtime, no background daemon, no network I/O.
- **Portable**: Rust standard library + serde; Linux, Windows, Android and OpenHarmony targets verified in CI.

## Platform support

| Platform | Status | Backend | Notes |
| --- | --- | --- | --- |
| Linux | Complete | `/proc`, `/sys`, `df`, `ip` | All mainstream distributions; no root required |
| Windows | Implemented | Fixed PowerShell/CIM script | Windows PowerShell 5.1+ with CIM/WMI |
| Android | Buildable | `/proc`, `/sys`, `getprop`, `wm` | SELinux and the app sandbox restrict some paths |
| OpenHarmony | Buildable | `/proc`, `/sys`, `param` | Some devices restrict `/sys`; run from a shell or native app |
| macOS / BSD | Minimal fallback | Standard library | Platform metadata only; add a collector to extend |

## Quick start

### Build from source

Rust 1.85 or newer is required.

```bash
git clone https://github.com/seedcm/my-info.git
cd my-info
cargo build --release
./target/release/mi --help
```

Install just the command:

```bash
cargo install --path crates/mi-cli
mi --version
```

Or use the installer (no root):

```bash
./install.sh                 # install to ~/.local/bin
./install.sh --prefix /opt   # custom prefix
./install.sh --uninstall
```

Gitee mirror (same commit as GitHub):

```bash
git clone https://gitee.com/seedcm/my-info.git
```

### First run

```bash
mi                 # short overview
mi all             # full report in the terminal
mi cpu j           # CPU as JSON
mi problem         # only problems
mi export -o report.json
```

## Command grammar

```text
mi [COMMAND] [MAIN...] [secondary...] [-flags...]
```

- `COMMAND`: a name or abbreviation, such as `system` / `sys` or `device` / `dev`. The default is `summary`.
- `MAIN`: one or more groups of uppercase letters selecting information domains, such as `SCM` or `A`. MAIN overrides the command's default sections.
- `secondary`: one or more groups of lowercase letters controlling format, detail and behaviour, such as `jd` or `bn`.
- A domain name also works after a command, for example `mi watch disk` or `mi export cpu`; the formal form is still `mi watch D`.
- `-flags`: conventional short and long options, such as `-j`, `-o report.json` or `--filter usb`.

### Commands

| Command | Aliases | Purpose |
| --- | --- | --- |
| `summary` | `sum`, `overview` | Short overview (default) |
| `all` | `everything`, `full` | Every domain |
| `system` | `sys`, `os` | OS, firmware, board, chassis |
| `cpu` | `proc` | Processor, topology, frequencies, caches |
| `memory` | `mem`, `ram` | RAM, swap, modules |
| `gpu` | `graphics`, `video` | Graphics adapters and drivers |
| `disk` | `storage`, `drive` | Block devices, mounts and usage |
| `network` | `net`, `nic` | Interfaces, addresses, traffic |
| `display` | `screen`, `monitor` | Monitors, connectors, EDID |
| `sensor` | `temp`, `thermal` | Temperatures, fans, voltages, power |
| `battery` | `bat` | AC and batteries |
| `device` | `dev`, `hw` | PCI/USB/platform/ACPI inventory |
| `driver` | `drv` | Kernel modules and bound drivers |
| `problem` | `prob`, `prb`, `issue` | Missing drivers, unknown/faulty/hot hardware |
| `health` | `hlt`, `check` | Aggregated health |
| `serve` | `srv` | JSON API and dashboard server |
| `ui` | `win`, `window` | Open one or more dashboard windows |
| `watch` | `mon` | Refresh in the terminal |
| `export` | `exp` | Write a report file |
| `caps` | `features` | Platform capabilities and sections |
| `config` | `cfg` | Show or initialise configuration |
| `version` | `ver` | Version |
| `help` | `h`, `?` | Help |
| `selftest` | `test` | Internal checks |
| `license` | `lic` | MIT license |

### MAIN parameters (uppercase, domains)

| Letter | Domain | Content |
| --- | --- | --- |
| `A` | all | Every domain |
| `S` | system | OS, firmware, board |
| `C` | cpu | Processor |
| `M` | memory | RAM and swap |
| `G` | gpu | Graphics |
| `D` | disk | Block devices and filesystems |
| `N` | network | Interfaces and addresses |
| `V` | display | Monitors and connectors |
| `T` | sensor | Temperatures, fans, power |
| `B` | battery | AC and batteries |
| `E` | device | PCI/USB/platform/ACPI |
| `R` | driver | Drivers and modules |
| `P` | problem | Problem list |
| `H` | health | Aggregated health |

### Secondary parameters (lowercase, output and behaviour)

| Parameter | Effect |
| --- | --- |
| `j` | JSON |
| `c` | CSV |
| `m` | Markdown |
| `h` | HTML |
| `t` | Coloured terminal table (default) |
| `p` | Plain text, no colour |
| `b` | Brief |
| `d` | Detailed |
| `a` | All details |
| `n` | No colour |
| `q` | Quiet (hide headings and notes) |
| `v` | Verbose diagnostics |
| `w` | Watch/live mode |
| `s` | Strict privacy |
| `r` | Reveal identifiers (explicit opt-in) |

### Options

| Option | Description |
| --- | --- |
| `-h, --help` | Help; after a command, command-specific help |
| `-V, --version` | Version |
| `-j, --json` | JSON |
| `-c, --csv` | CSV |
| `-m, --markdown` | Markdown |
| `--html` | HTML |
| `--format <name>` | text, plain, json, csv, markdown, html |
| `--level <name>` | brief, normal, detail, all |
| `--sections <list>` | Select sections by name or letter |
| `--privacy <mode>` | `standard` or `strict` |
| `--color <mode>` | `auto`, `always` or `never` |
| `--device-limit <n>` | Inventory device cap (1-5000) |
| `--cpu-sample-ms <n>` | CPU utilisation sample window (0-2000) |
| `--cache-ttl <ms>` | Server report cache TTL (0-60000) |
| `--rate-limit <n>` | Requests/minute/IP |
| `-b, --bind <ip>` | Bind address, default `127.0.0.1` |
| `-p, --port <port>` | Port, default `8787`; `0` picks a free port |
| `-t, --token <token>` | API token; required or generated for non-loopback binds |
| `--allow-origin <origin>` | Explicit CORS origin (never `*`) |
| `-i, --refresh <seconds>` | Watch/UI refresh interval; `0` disables UI auto refresh |
| `-f, --filter <text>` | Filter device, driver and problem rows |
| `-L, --limit <n>` | Limit inventory rows |
| `-o, --output <path>` | Write a file; infer format from the extension |
| `--panel <name>` | Dashboard panel, repeatable |
| `--window-size <WxH>` | Dashboard window size |
| `--title <text>` | Window title hint |
| `--app / --no-app` | Try a Chromium app window |
| `--open / --no-open` | Open a browser for serve/ui |
| `--init` | Write a default configuration |
| `--force` | Overwrite an existing configuration |
| `--config <path>` | Alternate configuration file |
| `--no-config` | Ignore the configuration file |
| `--compact` | Compact JSON |
| `--strict` | Strict privacy |
| `--reveal` | Show raw identifiers |
| `-n, --no-color` | Disable ANSI colour |
| `-q, --quiet` | Quiet |
| `-v, --verbose` | Verbose |
| `-w, --watch` | Terminal refresh mode |

Note: `-b` (dashed) is bind, while the positional `b` is brief; `-p` is port, while `p` is plain.

### Examples

```bash
mi                          # short overview
mi system                   # OS and firmware
mi cpu dj                   # CPU detail + JSON
mi all A -j                 # complete JSON
mi all SCM                  # system, CPU and memory only
mi device a                 # every device, including platform/ACPI
mi device --filter usb      # only USB-related rows
mi problem -j               # machine-readable problems
mi watch disk -i 2          # refresh disks every 2 seconds
mi serve -p 8787            # API + dashboard
mi ui --panel cpu --panel device
mi export -o report.json    # JSON inferred from extension
mi --sections cpu,memory -j # select domains with a long option
```

## Report formats

`mi -j` emits stable `mi.report/v1` JSON. Example (all values are placeholders):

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
    "hostname": "h***",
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

See [docs/api.md](docs/api.md) for all fields. JSON is never truncated by table rendering;
`--limit` controls the inventory cap (default 500).

## HTTP API and dashboard

```bash
mi serve                    # http://127.0.0.1:8787/
mi serve -p 9000 --open     # open a browser after binding
mi ui                       # open the overview window
mi ui --panel cpu --panel device
```

| Endpoint | Description |
| --- | --- |
| `GET /api/v1/report` | Full report or filtered by `sections` |
| `GET /api/v1/<section>` | One section, e.g. `/api/v1/cpu` |
| `GET /api/v1/metrics` | Prometheus text metrics |
| `GET /api/v1` | Endpoint and capability index |
| `GET /healthz` | Liveness probe |
| `GET /` | Dashboard |

Query parameters: `sections=cpu,memory`, `level=brief`, `compact=1`. The API is read-only;
there is no POST.

Security defaults:

- Bind to `127.0.0.1` only. A non-loopback bind requires a token; if none is supplied,
  a random token is generated and printed once.
- Send the token as `X-API-Token` or `?token=`. Tokens are never written to the config file.
- Host and Origin are validated; CORS requires an explicit origin and `*` is rejected.
- Per-IP rate limit (120 requests/minute by default), 8 concurrent connections, 16 KiB
  header limit.
- Strict CSP, `X-Content-Type-Options`, `Referrer-Policy`, `X-Frame-Options` and related headers.
- Static UI and `/healthz` are available without a token; data endpoints are not.

## Security and privacy

Default policy (`standard`):

| Value | Default | `--strict` | `--reveal` |
| --- | --- | --- | --- |
| Serial numbers, UUIDs | hidden | hidden | shown |
| MAC address | OUI kept, tail hidden | hidden | shown |
| Hostname | first character only | hidden | shown |
| IP address | shown | hidden | shown |
| Home-directory path | user name hidden | hidden | shown |
| Windows PnP instance path | truncated | truncated | shown |

- No user names, e-mail addresses, Wi-Fi SSIDs, domains or browser data are collected.
- The program makes no outbound network requests and sends no telemetry.
- Only fixed, read-only local helpers are used: `df` and `ip` on
  Linux/Android/OpenHarmony (`ip` supplies IPv4 address ownership and falls back to
  `/proc` when unavailable), `getprop`/`wm` on Android, `param` on OpenHarmony, and one
  encoded PowerShell script on Windows. No shell, no interpolation of user input.
- `--reveal` prints a warning to stderr; the report's `privacy` field becomes `revealed`.
- Please report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## Cross-platform builds

| Target | Command |
| --- | --- |
| Linux x86_64 | `cargo build --release` |
| Windows x86_64 | `cargo build --target x86_64-pc-windows-gnu` |
| Android aarch64 | `cargo build --target aarch64-linux-android` |
| OpenHarmony aarch64 | `cargo build --target aarch64-unknown-linux-ohos` |

```bash
rustup target add x86_64-pc-windows-gnu
rustup target add aarch64-linux-android
rustup target add aarch64-unknown-linux-ohos
cargo check --workspace --all-targets --target aarch64-unknown-linux-ohos
```

Linking Android/OpenHarmony binaries requires the local NDK/SDK linker configuration.
The repository never commits machine-specific paths. Windows works with MSVC or mingw-w64;
the only native dependency is `getrandom`.

## Architecture

```text
crates/
  mi-core/                 data model, engine, renderers
    src/model.rs           stable Report structure
    src/engine.rs          request orchestration and sorting
    src/collectors/        Collector trait and platform registry
      linux/               /proc, /sys, EDID, df, ip, getprop/param
      windows/             fixed PowerShell/CIM query and mapping
      fallback.rs          minimal report for other platforms
    src/render/            text / JSON / CSV / Markdown / HTML
  mi-cli/                  mi binary, args, config, HTTP server, browser launcher
    web/                   build-free dashboard assets
docs/                      command, API, architecture, platform and privacy docs
scripts/                   smoke test and privacy scan
packaging/systemd/         example user service
```

The `Collector` trait exposes only `id`, `sections` and `collect`; the platform registry is
chosen at compile time. A typed `Context` cache avoids repeated PCI/USB/mount reads within
one report. A panicking collector becomes a report note and cannot take down other sections.

Design choices:

- **Rust**: no GC, a single binary, memory safety, and first-class Android/OpenHarmony targets.
- **No async runtime**: the HTTP server uses bounded standard-library threads; the CLI runs once.
- **No bundled ID database**: PCI/USB names come from the system `pci.ids`/`usb.ids` when
  available; raw IDs are shown otherwise, and a missing database is not reported as a hardware fault.
- **JSON first**: every format is derived from the same `Report`, and the API matches the CLI.

## Tests and quality

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/privacy-scan.sh
bash scripts/smoke.sh
```

CI runs formatting, Clippy and tests on Ubuntu, tests on Windows, and cross-checks the
Windows/Android/OpenHarmony targets. Test fixtures contain no real host or user data.

## Known limitations

- Friendly names on Linux depend on distribution `pci.ids`/`usb.ids`; without them raw IDs are
  shown and devices are marked unrecognised.
- Android/OpenHarmony restrict `/sys` through SELinux/sandboxing; missing fields are expected
  and recorded as notes.
- Windows requires Windows PowerShell 5.1+ and working CIM/WMI; stripped images may lack classes.
- SMART, NVMe health logs and some fans/voltages need root or extra tools; my-info does not
  call privileged interfaces by default.
- NVIDIA VRAM, temperature and utilisation are often unavailable through `/sys` and are left
  empty; no external command is invoked to guess them.
- Wi-Fi SSIDs, login names, domains and browser history are intentionally not collected.
- The dashboard is a browser window (Chromium-based browsers can show it as an app window),
  not a native GUI toolkit. Put remote access behind a TLS reverse proxy.

## License

MIT, see [LICENSE](LICENSE). Copyright (c) 2026 my-info contributors.

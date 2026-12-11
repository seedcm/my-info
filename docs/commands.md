# Command reference

## Grammar

```text
mi [COMMAND] [MAIN...] [items...] [secondary...] [-flags...]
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

- with no MAIN: the command is `summary` and detail defaults to `brief`;
- with MAIN: the command is `all` and only the selected domains are collected;
- explicit detail (`d`/`a`/`--level`) overrides the summary's brief default.

MAIN overrides the command's default sections. For example `mi cpu S` selects only the
system section, and `mi all SCM` selects system, CPU and memory. `--sections` takes
precedence over MAIN.

## Commands

| Command | Aliases | Default sections |
| --- | --- | --- |
| `summary` | `sum`, `overview` | curated overview set, brief |
| `all` | `everything`, `full` | all |
| `system` | `sys`, `os` | system |
| `cpu` | `proc` | cpu |
| `memory` | `mem`, `ram` | memory |
| `gpu` | `graphics`, `video` | gpu |
| `disk` | `storage`, `drive` | disk |
| `network` | `net`, `nic` | network |
| `display` | `screen`, `monitor` | display |
| `sensor` | `temp`, `thermal` | sensor |
| `battery` | `bat` | battery |
| `device` | `dev`, `hw` | device |
| `driver` | `drv` | driver |
| `problem` | `prob`, `prb`, `issue` | problem |
| `health` | `hlt`, `check` | health |
| `app` | `process`, `ps`, `task` | app (processes + windows) |
| `explain` | `why`, `inspect`, `diagnose` | none |
| `serve` | `srv` | server, all |
| `ui` | `win`, `window` | server, all |
| `watch` | `mon` | all, live |
| `export` | `exp` | all or selected |
| `caps` | `features` | none |
| `config` | `cfg` | none |
| `version` | `ver` | none |
| `help` | `h`, `?` | none |
| `selftest` | `test` | internal |
| `license` | `lic` | none |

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
| `-L, --limit <n>` | inventory device/process cap (1-5000; default 500) |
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
mi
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

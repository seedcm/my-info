# Privacy and data handling

## Principles

1. Collect only what is needed to describe the machine.
2. Hide identifying values by default; make exposure explicit and visible.
3. Never send data anywhere. There is no telemetry, update check or remote lookup.
4. Keep the API local by default and require authentication when it is not.
5. Keep the repository free of real host/user data, including examples and test fixtures.

## What is collected

- OS and firmware version, board and chassis model, uptime, timezone.
- CPU model, vendor, topology, frequencies, caches, selected feature flags.
- RAM/swap totals and (where available) memory module model/speed/capacity.
- GPU model, driver version, VRAM, temperature/utilization when the kernel exposes them.
- Disk model, size, bus type, health and filesystem usage.
- Network interface names, link state, speed, counters, local IP addresses and MAC
  (masked by default).
- Monitor make/model, EDID size, resolution, refresh rate and serial (masked).
- Temperatures, fans, voltages, current and power from hwmon/thermal.
- Battery status, charge, health, power, cycles, model (serial masked).
- PCI/USB/platform/ACPI inventory: IDs, class, driver binding, error counters, modalias.
  USB serials and Windows PnP instance paths are masked.
- Problems derived from the above, such as missing drivers, unknown IDs, thermal thresholds,
  low disk space and battery degradation.
- App inspection: PID, process name, owner UID (masked by default), CPU time/usage, memory,
  threads, start time, executable name, window title/class and geometry. Command arguments
  are only shown with `--reveal`.

## What is not collected

- Home directory contents, shell history, environment secrets, process environment blocks,
  clipboard, keystrokes, browser history and document contents. Process owner names are read
  only for the app inspector and are masked by default.
- E-mail addresses, domains, Wi-Fi SSIDs, browser data.
- Files outside `/proc`, `/sys`, the fixed config location and the user-selected output path.
- Password hashes, SSH keys, tokens or credentials from other applications.
- Public IP addresses (no external service is contacted).
- Kernel addresses or module load addresses (only module names/versions are used).

## Redaction matrix

| Value | standard (default) | strict | reveal |
| --- | --- | --- | --- |
| Disk/USB/EDID/battery serials | hidden | hidden | shown |
| UUIDs | hidden | hidden | shown |
| MAC address | OUI + hidden tail | hidden | shown |
| Hostname | first character + stars | hidden | shown |
| IPv4/IPv6 | shown | hidden | shown |
| Home directory component | hidden | hidden | shown |
| Process owner | `<redacted>` | `<redacted>` | user name |
| Process command | executable only | `<redacted>` | full command line |
| Window title | shown (user/host/path masked) | `<redacted>` | shown |
| Window class / app | shown | shown | shown |
| Windows PnP instance segment | truncated | truncated | shown |
| Device model/product names | shown | shown | shown |
| Driver/module names | shown | shown | shown |
| Temperatures/usage/health | shown | shown | shown |

Device model names are hardware facts, not personal identifiers. They are required for the
inventory to be useful. Serial numbers and instance paths are the identifying values.

## Enforcement

- App collectors additionally use `Privacy::text`/`path` for titles and commands; standard
  mode keeps window titles because they are needed to select a target, while strict mode
  redacts them. Process command arguments require `--reveal`.
- Collectors call `Privacy::serial`, `mac`, `hostname`, `ip`, `path` and `device_id` at the
  point where values enter the report. Rendering cannot accidentally re-expose raw values.
- The report's `privacy` field is `standard`, `strict` or `revealed` so consumers can tell
  what they received.
- `--reveal` prints a warning on stderr and requires an explicit flag. It is rejected together
  with `--strict`.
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

- A local user accidentally sharing a report/export containing identifiers → default masks
  and explicit `--reveal`.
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
- Confidentiality of the data after the user explicitly uses `--reveal` or exports it.
- TLS termination (use a reverse proxy).

## Reporting

Please report privacy or security issues privately as described in
[SECURITY.md](../SECURITY.md). Do not attach real reports or serial numbers to public issues.

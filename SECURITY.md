# Security policy

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | yes |
| older | no |

## Reporting a vulnerability

Please use GitHub's private vulnerability reporting on
https://github.com/seedcm/my-info (Security → Report a vulnerability), or contact the
maintainers through the repository profile. Do not open a public issue for:

- token or authentication bypasses;
- CORS/Origin/Host validation bypasses;
- command or argument injection;
- path traversal or arbitrary file read/write through the server;
- privacy leaks that expose identifiers by default;
- crashes triggered by untrusted local network requests.

Include the version, platform, a minimal reproduction, and the expected/actual behaviour.
Remove real hostnames, serial numbers, tokens and IP addresses from logs. We aim to
acknowledge reports within a few days and will coordinate disclosure after a fix.

## Security model

- No outbound network requests and no telemetry.
- Linux/Android/OpenHarmony collectors read `/proc` and `/sys` and call only fixed, read-only
  helpers (`df`, `ip`, `hyprctl`, `wmctrl`, `getprop`, `wm`, `param`). No shell is used.
  App targets are only used as filters, never concatenated into a helper command.
- Windows uses one embedded, fixed PowerShell script via `-EncodedCommand`; no user input is
  interpolated, no shell, 25-second timeout.
- The HTTP server binds to loopback by default; non-loopback binds require a token of at least
  16 characters (or a generated 48-hex-character token),
  validates Host and Origin, disables wildcard CORS, limits request size/time and concurrency,
  and applies rate limiting.
- Tokens are generated with the OS RNG (getrandom), compared in constant time, never written
  to configuration, and printed only once when auto-generated.
- The dashboard embeds its assets, uses no template interpolation of data into HTML, and
  strips the token from the URL.
- Export files are written with mode `0600` on Unix.
- Reports mask serial numbers, UUIDs, hostnames, MAC tails, home-directory names, process
  owners and command arguments by default. Standard mode shows window titles (needed for
  target selection); `--strict` redacts titles and commands. `--reveal` is explicit and warns.
- The code forbids unsafe Rust in all crates.

## Dependency policy

Runtime dependencies are deliberately minimal: serde, serde_json and getrandom. The build
uses the stable Rust toolchain. CI runs formatting, Clippy with warnings denied, tests and
cross-target checks. Dependency updates should be reviewed for supply-chain changes.

## Non-goals

- Protecting data from a local attacker with the same privileges as the user.
- Providing TLS or acting as a public internet service.
- Preventing a user from sharing a deliberately revealed or exported report.

# Changelog

All notable changes to this project are documented here.

## 0.1.0

Initial release.

- Cross-platform `mi` command with the specification grammar (COMMAND + MAIN + secondary + flags).
- Sections: system, CPU, memory, GPU, disk, network, display, sensor, battery, device, driver,
  problem, health.
- Linux/Android/OpenHarmony sysfs/procfs collectors, Windows PowerShell/CIM backend, fallback
  collector for other platforms.
- Text, plain, JSON, CSV, Markdown and HTML output.
- Read-only HTTP API, Prometheus metrics and a build-free multi-window dashboard.
- Privacy default masks, strict mode and explicit reveal.
- Token-protected non-loopback binds, Host/Origin validation, CORS, rate limiting and security
  headers.
- Unit, integration and cross-target checks; CI, installer scripts and systemd unit example.

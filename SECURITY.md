# Security policy

## 中文说明

### 支持版本

| 版本 | 支持 |
| --- | --- |
| 0.1.x | 是 |
| 更早版本 | 否 |

### 报告漏洞

请通过 https://github.com/seedcm/my-info 的 GitHub 私密漏洞报告（Security → Report a
vulnerability），或通过仓库资料联系维护者。以下问题请不要公开提交 issue：

- token 或认证绕过；
- CORS、Origin、Host 校验绕过；
- 命令或参数注入；
- 通过服务端进行路径穿越或任意文件读写；
- 在明确请求 `--strict` 时仍泄露标识符，或超出文档策略的意外泄露；
- 由不可信本地网络请求触发的崩溃。

报告请包含版本、平台、最小复现步骤、期望行为和实际行为。日志中的真实主机名、序列号、
token 和 IP 地址请先删除。我们通常会在几天内确认，并在修复后协调披露。

### 安全模型

- 程序不发起任何出站网络请求，不上传遥测。
- Linux/Android/OpenHarmony 采集器只读 `/proc`、`/sys`，只调用固定的只读辅助程序
  （`df`、`ip`、`hyprctl`、`wmctrl`、`getprop`、`wm`、`param`），不经过 shell。
  进程/窗口目标只作为过滤条件，绝不拼进辅助命令。
- Windows 仅通过 `-EncodedCommand` 执行一个内嵌固定 PowerShell 脚本；不插值用户输入，
  不使用 shell，25 秒超时。
- HTTP 默认只监听回环地址；非回环绑定必须提供至少 16 字符的 token（或自动生成 48 位
  十六进制 token），校验 Host/Origin，禁止通配 CORS，限制请求大小、时间和并发，并限流。
- token 使用操作系统随机源（getrandom）生成，常量时间比较，从不写入配置；自动生成时
  只打印一次。
- 仪表盘资源内嵌，不使用数据插值生成 HTML，并从地址栏移除 token。
- Unix 导出的文件权限为 `0600`。
- **默认完整显示**本机序列号、UUID、主机名、MAC、IP、进程用户名、命令参数和窗口标题，
  因为本机所有者应完全掌握这些信息。`--strict` 是主动遮蔽开关，适合分享报告；
  `--reveal` 保留用于兼容。
- 所有 crate 均禁止 unsafe Rust。

### 依赖策略

运行时依赖只有 serde、serde_json 和 getrandom；使用稳定版 Rust 工具链。CI 运行格式检查、
Clippy（警告视为错误）、测试和跨平台检查。依赖升级必须审查供应链变化。

### 非目标

- 不防御与当前用户同权限的本地攻击者。
- 不提供 TLS，不作为公网服务。
- 不阻止用户主动分享已显示或导出的报告。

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
- privacy leaks when `--strict` is requested, or unexpected leaks outside the documented policy;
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
- Reports show complete local serial numbers, UUIDs, hostnames, MAC addresses, IP addresses,
  process owners, command arguments and window titles by default: the local owner has full
  access to the machine. `--strict` is the explicit masking switch for sharing; `--reveal`
  remains for compatibility.
- The code forbids unsafe Rust in all crates.

## Dependency policy

Runtime dependencies are deliberately minimal: serde, serde_json and getrandom. The build
uses the stable Rust toolchain. CI runs formatting, Clippy with warnings denied, tests and
cross-target checks. Dependency updates should be reviewed for supply-chain changes.

## Non-goals

- Protecting data from a local attacker with the same privileges as the user.
- Providing TLS or acting as a public internet service.
- Preventing a user from sharing a deliberately revealed or exported report.

# Platform notes and build guide / 平台说明与构建指南

## 中文说明

| 平台 | 后端 | 状态 | 运行要求 |
| --- | --- | --- | --- |
| Linux | `/proc`、`/sys`、`df`、`ip`、`hyprctl`/`wmctrl`、`pci.ids` | 完整 | 标准 procfs/sysfs；无需 root；窗口工具可选 |
| Windows | PowerShell/CIM 固定脚本 + `Get-Process` | 已实现/交叉检查 | PowerShell 5.1+、CIM/WMI |
| Android | `/proc`、`/sys`、`getprop`、`wm` | 可构建 | Termux/原生二进制；SELinux 限制 |
| OpenHarmony | `/proc`、`/sys`、`param` | 可构建 | 部分设备限制 `/sys` |
| macOS/BSD | 标准库 | 基础回退 | 仅平台信息 |

### Linux 数据来源

- CPU 拓扑/频率：`/sys/devices/system/cpu`、`/proc/stat`、`/proc/cpuinfo`。
- 内存/NUMA：`/proc/meminfo`、`/sys/devices/system/node`。
- 磁盘：`/sys/block`、`/proc/mounts`，容量用固定 `df -P -k`；普通 df 漏掉的 bind mount
  会按挂载点再次查询。
- PCI/USB/平台/ACPI：`/sys/bus/*/devices`；友好名称读取发行版 `pci.ids`/`usb.ids`。
- 显示：`/sys/class/drm` 和 EDID。
- 传感器/电源：`/sys/class/hwmon`、`/sys/class/thermal`、`/sys/class/power_supply`。
- 网络：`/sys/class/net`、`/proc/net/route`、`ip -o -4 addr`、`/proc/net/fib_trie`（回退）、
  `/proc/net/if_inet6`、`/proc/net/wireless`。
- 应用：`/proc/<pid>/status|stat|cmdline`；`mi monitor` 从 `stat` 的 PPid 构建完整进程树。
  窗口用 Hyprland `hyprctl clients -j` 或 X11 `wmctrl -lp`。窗口工具缺失时只显示进程。

### 权限与限制

- 普通运行不需要 root。SMART、DMI 序列号、部分风扇/电压可能需要额外权限；程序默认不调用
  需要特权的接口。
- 容器中的 DMI/`/sys` 可能来自宿主机；程序不会尝试逃逸命名空间。
- 网络文件系统可能拖慢 `df`；程序只做固定只读调用，并可优雅降级。
- 默认完整显示本机标识；`--strict` 才会遮蔽路径、用户名、命令、窗口标题等。
- Windows 进程 CPU 是启动以来的平均值；`mi monitor` 通过 `Win32_Process.ParentProcessId` 构建进程树，窗口几何/类信息受 `Get-Process` 限制。
- Android/OpenHarmony 的 `/sys` 和进程访问受 SELinux/沙箱限制；窗口枚举通常不可用。
- 实际链接 Android/OpenHarmony 需要本地 NDK/SDK linker；仓库不提交机器相关路径。

## English


## Summary

| Platform | Backend | Status | Runtime requirements |
| --- | --- | --- | --- |
| Linux | `/proc`, `/sys`, `df`, `ip`, `hyprctl`/`wmctrl`, `pci.ids` | Complete | Standard procfs/sysfs; no root; window tool optional |
| Windows | PowerShell/CIM | Implemented, cross-checked | Windows PowerShell 5.1+; CIM/WMI |
| Android | `/proc`, `/sys`, `getprop`, `wm` | Buildable | Termux/native binary; SELinux limits |
| OpenHarmony | `/proc`, `/sys`, `param` | Buildable | OHOS NDK; restricted `/sys` |
| macOS/BSD | Standard library | Minimal fallback | Platform metadata only |

## Linux

### Data sources

- `/etc/os-release`, `/proc/sys/kernel/*`, DMI under `/sys/class/dmi/id`.
- CPU topology/frequency under `/sys/devices/system/cpu`, caches, `/proc/stat` for usage.
- Memory from `/proc/meminfo` and NUMA under `/sys/devices/system/node`.
- Block devices from `/sys/block`, mounts from `/proc/mounts`, usage from `df -P -k`;
  bind mounts omitted by a plain `df` are queried explicitly.
- PCI from `/sys/bus/pci/devices`, USB from `/sys/bus/usb/devices`, platform/ACPI buses.
- DRM connectors and EDID from `/sys/class/drm`.
- hwmon and thermal zones from `/sys/class/hwmon` and `/sys/class/thermal`.
- Power supplies from `/sys/class/power_supply`.
- Processes from `/proc/<pid>/status|stat|cmdline`; window list from `hyprctl clients -j`
  (Hyprland) or `wmctrl -lp` (X11). Missing window tools only disable the window table.
- Network from `/sys/class/net`, `/proc/net/route`, `ip -o -4 addr`,
  `/proc/net/fib_trie` (fallback), `/proc/net/if_inet6` and `/proc/net/wireless`.

### Permissions and quirks

- No root is required for normal operation. Some DMI serials, SMART data, firmware details
  and fan controls are unavailable or intentionally not read.
- In containers, DMI and some `/sys` trees are host-provided; the report notes container
  detection but does not try to escape the namespace.
- Network filesystems can make `df` slow; it uses fixed invocations and can be skipped when
  unavailable. Bind mounts omitted by a plain `df` are queried in one extra call.
- Process names, PIDs, window titles and geometry depend on kernel permissions and the
  compositor. Standard mode shows complete command lines, user names and window titles;
  `--strict` redacts them.
- Friendly PCI/USB names use the distribution databases:
  `/usr/share/hwdata/pci.ids`, `/usr/share/misc/pci.ids`, `/usr/share/pci.ids`;
  `/usr/share/hwdata/usb.ids`, `/usr/share/misc/usb.ids`, `/var/lib/usbutils/usb.ids`.
  Environment overrides `MI_PCI_IDS` and `MI_USB_IDS` exist for testing.
- A missing database is not classified as a hardware problem; unidentified IDs are shown.

### Build and install

```bash
cargo build --release
./target/release/mi selftest
./target/release/mi all -j > report.json
```

Use `./install.sh` for a user installation. The example systemd user unit is in
`packaging/systemd/my-info.service`; adjust `ExecStart` if the binary is elsewhere.

```bash
mkdir -p ~/.config/systemd/user
cp packaging/systemd/my-info.service ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now my-info
```

The default service binds `127.0.0.1:8787` and does not need a token. Put remote access behind
a TLS reverse proxy and supply `MI_API_TOKEN` through an environment file.

## Windows

### Implementation

The binary embeds one fixed PowerShell script, encodes it as UTF-16LE/base64 and passes it via
`-EncodedCommand`. It queries CIM classes including:

- `Win32_OperatingSystem`, `Win32_ComputerSystem`, `Win32_BIOS`, `Win32_BaseBoard`,
  `Win32_SystemEnclosure`;
- `Win32_Processor`, `Win32_PhysicalMemory`, `Win32_PageFileUsage`;
- `Win32_VideoController`, `Win32_DesktopMonitor`;
- `Win32_DiskDrive`, `Win32_DiskPartition`, `Win32_LogicalDisk`,
  `Win32_LogicalDiskToPartition`, `Get-PhysicalDisk`;
- `Win32_NetworkAdapter`, `Win32_NetworkAdapterConfiguration`;
- `Win32_Battery`, `MSAcpi_ThermalZoneTemperature`;
- `Win32_PnPEntity`, `Win32_PnPSignedDriver`, `Win32_SystemDriver`;
- `Get-Process` for process CPU time, working set, threads, start time, command path and
  `MainWindowTitle`; windows are derived from GUI processes.

The snapshot is one JSON object, cached per report. The process has a 25-second timeout and
does not use the shell. Names, versions and error codes are mapped in Rust; the same privacy
policy applies; standard mode keeps full PnP instance IDs, while `--strict` truncates the
instance part.

### Requirements and limitations

- Windows PowerShell 5.1 or PowerShell 7 (`powershell.exe` then `pwsh.exe`).
- Working CIM/WMI; stripped Windows images, Windows PE and some server core roles may lack
  classes. Missing classes degrade to notes rather than aborting.
- `Get-PhysicalDisk` requires the Storage module and may be slower; it only supplies media
  type, bus type and health.
- Temperature data depends on ACPI thermal zones and is often absent on desktops.
- GPU VRAM is limited by `AdapterRAM` precision; NVIDIA/AMD runtime telemetry is not available
  without vendor tools, which are intentionally not called.
- Process CPU is a lifetime/start-time average on Windows; window geometry and class are not
  available from `Get-Process`. Use `--process`, `--application` or `--pid` to target a GUI app.

### Build

Use MSVC or GNU:

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
.\target\x86_64-pc-windows-gnu\release\mi.exe --version
```

`cargo check` for this target does not require mingw; linking does. The repository does not
commit linker paths.

For a login service, use Task Scheduler with `--no-open` or start `mi serve` manually.

## Android

### Build

Install the Android NDK and a Rust target:

```bash
rustup target add aarch64-linux-android
cargo build --release --target aarch64-linux-android
```

Configure the linker locally, for example in `~/.cargo/config.toml`:

```toml
[target.aarch64-linux-android]
linker = "/path/to/ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android21-clang"
```

Do not commit this file. Push or copy the binary to the device (`adb push`), run it from a
shell/Termux, and use `mi serve` for a browser dashboard.

### Data and restrictions

- `/proc` provides CPU, memory, load, mounts and network; some files are hidden by SELinux.
- `/sys/class/power_supply`, `/sys/class/thermal` and some hwmon paths usually work.
- `/proc/<pid>` exposes the app's own process tree; other apps require permission. Window
  enumeration is usually unavailable in the app sandbox, so `mi app` may show processes only.
- `getprop` supplies product, build and timezone fields; `wm size` supplies the internal
  display resolution when `/sys/class/drm` is not available.
- PCI/USB trees are absent or restricted on most phones; these sections can be empty.
- A normal Android app cannot run arbitrary shell binaries. Run `mi` from Termux, adb shell,
  or embed the core in a native component with the required permissions. The tool does not
  attempt to bypass SELinux.

### Termux notes

```bash
pkg install rust clang
cargo build --release
./target/release/mi serve -p 8787
```

Open `http://127.0.0.1:8787/` in the device browser. For other devices on the LAN, bind a
non-loopback address and use the generated token; consider a reverse proxy.

## OpenHarmony

### Build

Use the OpenHarmony NDK and the standard Rust target:

```bash
rustup target add aarch64-unknown-linux-ohos
cargo build --release --target aarch64-unknown-linux-ohos
```

Configure the OHOS linker locally (do not commit machine paths). The project passes
`cargo check --all-targets` for this target in CI.

### Runtime

- `/proc` and part of `/sys` are available in the shell/native context; application sandboxes
  restrict many paths.
- `param get` supplies product, build, API version and device type.
- DMI, PCI, DRM and hwmon may be missing; sections degrade with notes.
- For a HarmonyOS application, expose the HTTP API from a native process or reuse `mi-core`
  from a native module. The CLI itself is not an ArkTS application.

## macOS and BSD

The fallback collector reports the platform, architecture and a note that no dedicated
backend exists. Build with `cargo build --release`; all other code is portable. Contributions
that add `sysctl`/IOKit collectors would be welcome.

## Cross-check matrix

Verified in CI:

```bash
cargo check --workspace --all-targets --target x86_64-pc-windows-gnu
cargo check --workspace --all-targets --target aarch64-linux-android
cargo check --workspace --all-targets --target aarch64-unknown-linux-ohos
```

The host test suite covers Linux end-to-end. Windows runs the CLI integration tests in CI.
Android/OpenHarmony checks compile the code but do not execute device tests.

## Packaging

- `install.sh`: build and install to `~/.local/bin` (or `--prefix`); `--uninstall`.
- `install.ps1`: build and copy to `%USERPROFILE%\.cargo\bin`; `-Uninstall`.
- `packaging/systemd/my-info.service`: user service for Linux.
- No prebuilt binaries are committed; builds are reproducible from the tag with the Rust
  toolchain shown in the README.

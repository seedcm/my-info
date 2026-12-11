//! Linux/Android/OpenHarmony process and window inspection.
//!
//! Process data comes from /proc. Window data is optional: Hyprland's
//! `hyprctl clients -j` is used when available, with `wmctrl -lp` as an X11
//! fallback. No user input is passed to either helper.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, UNIX_EPOCH};

use serde_json::Value;

use crate::context::Context;
use crate::model::{ProcessInfo, Report, WindowInfo};
use crate::sections::Sections;
use crate::time;
use crate::util;

use super::Collector;
use super::inventory;

const USER_HZ: f64 = 100.0;
const DEFAULT_PROCESS_LIMIT: usize = 20;
const MAX_TARGET_PROCESSES: usize = 100;
const WINDOW_LIMIT: usize = 50;

pub struct AppCollector;

impl Collector for AppCollector {
    fn id(&self) -> &'static str {
        "linux.app"
    }

    fn sections(&self) -> Sections {
        Sections::APP
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> crate::error::Result<()> {
        let mut windows = read_windows(ctx, report);
        let window_map = group_windows(&windows);
        let mut processes = read_processes(ctx, &windows, &window_map);
        if ctx.targets.is_empty() {
            processes.sort_by(|left, right| {
                right
                    .cpu_percent
                    .unwrap_or(0.0)
                    .total_cmp(&left.cpu_percent.unwrap_or(0.0))
                    .then_with(|| right.memory_bytes.cmp(&left.memory_bytes))
                    .then_with(|| left.pid.cmp(&right.pid))
            });
            let limit = if ctx.device_limit >= 500 {
                DEFAULT_PROCESS_LIMIT
            } else {
                ctx.device_limit.clamp(1, 200)
            };
            processes.truncate(limit);
        } else {
            processes.truncate(MAX_TARGET_PROCESSES);
            if processes.is_empty() && windows.is_empty() {
                report.note(format!(
                    "no process or window matched the target filters ({})",
                    target_summary(ctx)
                ));
            }
        }

        if !ctx.targets.is_empty() {
            let selected_pids: HashSet<u32> = processes.iter().map(|process| process.pid).collect();
            windows.retain(|window| {
                window.pid.is_some_and(|pid| selected_pids.contains(&pid))
                    || window_matches(ctx, window)
            });
            if windows.is_empty() && !processes.is_empty() {
                report
                    .note("no window matched the target filters; showing matching processes only");
            }
        }

        report.processes = processes;
        report.windows = windows.into_iter().take(WINDOW_LIMIT).collect();
        Ok(())
    }
}

fn window_matches(ctx: &Context, window: &WindowInfo) -> bool {
    let class = window.class.as_deref().unwrap_or("");
    let title = window.title.as_str();
    ctx.targets.windows.iter().any(|needle| {
        class
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase())
            || title
                .to_ascii_lowercase()
                .contains(&needle.to_ascii_lowercase())
    }) || ctx.targets.applications.iter().any(|needle| {
        class
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase())
            || title
                .to_ascii_lowercase()
                .contains(&needle.to_ascii_lowercase())
    })
}

fn target_summary(ctx: &Context) -> String {
    let mut parts = Vec::new();
    if !ctx.targets.pids.is_empty() {
        parts.push(format!(
            "pid={}",
            ctx.targets
                .pids
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    if !ctx.targets.processes.is_empty() {
        parts.push(format!("process={}", ctx.targets.processes.join(",")));
    }
    if !ctx.targets.windows.is_empty() {
        parts.push(format!("window={}", ctx.targets.windows.join(",")));
    }
    if !ctx.targets.applications.is_empty() {
        parts.push(format!(
            "application={}",
            ctx.targets.applications.join(",")
        ));
    }
    parts.join(" ")
}

#[derive(Debug, Clone, Default)]
struct RawProcess {
    pid: u32,
    name: String,
    state: Option<String>,
    uid: Option<u32>,
    threads: Option<u32>,
    rss_bytes: Option<u64>,
    virtual_bytes: Option<u64>,
    utime: u64,
    stime: u64,
    starttime: u64,
    command: Option<String>,
}

impl RawProcess {
    fn cpu_ticks(&self) -> u64 {
        self.utime.saturating_add(self.stime)
    }
}

fn read_processes(
    ctx: &Context,
    windows: &[WindowInfo],
    window_map: &HashMap<u32, Vec<usize>>,
) -> Vec<ProcessInfo> {
    let current_uid = read_current_uid(ctx);
    let boot = read_boot_epoch(ctx);
    let mut raw = Vec::new();
    for path in util::list_dir(ctx.path("/proc")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        if let Some(process) = read_process(ctx, pid) {
            if process.uid.is_none() && current_uid.is_some() {
                continue;
            }
            if ctx.targets.is_empty() && current_uid.is_some() && process.uid != current_uid {
                continue;
            }
            raw.push(process);
        }
    }

    let mut selected: Vec<&RawProcess> = if ctx.targets.is_empty() {
        raw.iter().collect()
    } else {
        raw.iter()
            .filter(|process| {
                if ctx.targets.pids.contains(&process.pid) {
                    return true;
                }
                let (class, title) = window_info(process.pid, windows, window_map);
                ctx.targets.matches(
                    process.pid,
                    &process.name,
                    process.command.as_deref().unwrap_or(""),
                    class.as_deref(),
                    title.as_deref(),
                )
            })
            .collect()
    };

    let first: HashMap<u32, u64> = selected.iter().map(|p| (p.pid, p.cpu_ticks())).collect();
    let sample = ctx.cpu_sample().min(Duration::from_millis(500));
    if !sample.is_zero() {
        std::thread::sleep(sample);
    }
    let second: HashMap<u32, u64> = if sample.is_zero() {
        HashMap::new()
    } else {
        selected
            .iter()
            .filter_map(|process| proc_ticks(ctx, process.pid).map(|ticks| (process.pid, ticks)))
            .collect()
    };
    let sample_seconds = sample.as_secs_f64();

    let mut output = Vec::new();
    for process in selected.drain(..) {
        let delta = second
            .get(&process.pid)
            .copied()
            .zip(first.get(&process.pid).copied())
            .map(|(after, before)| after.saturating_sub(before));
        let cpu_percent = if sample_seconds > 0.0 {
            delta.map(|ticks| (ticks as f64 / USER_HZ / sample_seconds * 100.0) as f32)
        } else {
            None
        };
        let cpu_time_ms = Some((process.cpu_ticks() as f64 / USER_HZ * 1000.0) as u64);
        let (class, _title) = window_info(process.pid, windows, window_map);
        let application = class.or_else(|| Some(process.name.clone()));
        output.push(ProcessInfo {
            pid: process.pid,
            name: process.name.clone(),
            application,
            user: process
                .uid
                .map(|uid| privacy_user(ctx, uid))
                .filter(|value| !value.is_empty()),
            state: process.state.clone(),
            cpu_percent,
            cpu_time_ms,
            memory_bytes: process.rss_bytes,
            virtual_bytes: process.virtual_bytes,
            threads: process.threads,
            started_at: boot.and_then(|boot| {
                let started = boot.checked_add(process.starttime / 100)?;
                Some(time::iso8601(UNIX_EPOCH + Duration::from_secs(started)))
            }),
            command: process.command.clone(),
            window_count: window_map.get(&process.pid).map(Vec::len).unwrap_or(0),
        });
    }
    output.sort_by(|left, right| {
        right
            .cpu_percent
            .unwrap_or(0.0)
            .total_cmp(&left.cpu_percent.unwrap_or(0.0))
            .then_with(|| right.memory_bytes.cmp(&left.memory_bytes))
            .then_with(|| left.pid.cmp(&right.pid))
    });
    output
}

fn proc_ticks(ctx: &Context, pid: u32) -> Option<u64> {
    let stat = ctx.read(&format!("/proc/{pid}/stat"))?;
    let (utime, stime, _) = parse_stat(&stat)?;
    Some(utime.saturating_add(stime))
}

fn read_process(ctx: &Context, pid: u32) -> Option<RawProcess> {
    let base = format!("/proc/{pid}");
    let status = ctx.read(&format!("{base}/status"))?;
    let stat = ctx.read(&format!("{base}/stat"))?;
    let (utime, stime, starttime) = parse_stat(&stat)?;
    let name = field(&status, "Name:").unwrap_or_else(|| pid.to_string());
    let command = read_command(ctx, pid, &name);
    let mut process = RawProcess {
        pid,
        name: name.clone(),
        state: field(&status, "State:"),
        uid: field(&status, "Uid:").and_then(|uid| uid.split_whitespace().next()?.parse().ok()),
        threads: field(&status, "Threads:").and_then(|value| value.parse().ok()),
        rss_bytes: field(&status, "VmRSS:")
            .and_then(|value| value.split_whitespace().next()?.parse::<u64>().ok())
            .map(|kb| kb.saturating_mul(1024)),
        virtual_bytes: field(&status, "VmSize:")
            .and_then(|value| value.split_whitespace().next()?.parse::<u64>().ok())
            .map(|kb| kb.saturating_mul(1024)),
        utime,
        stime,
        starttime,
        command,
    };
    if process.name.is_empty() {
        process.name = format!("pid {pid}");
    }
    Some(process)
}

fn read_command(ctx: &Context, pid: u32, fallback: &str) -> Option<String> {
    let bytes = std::fs::read(ctx.path(&format!("/proc/{pid}/cmdline"))).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let parts: Vec<String> = bytes
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect();
    let full = parts.join(" ");
    if ctx.privacy.reveal {
        Some(ctx.privacy.path(full))
    } else if ctx.privacy.mode == crate::privacy::PrivacyMode::Strict {
        Some("<redacted>".to_string())
    } else {
        let executable = parts.first()?;
        Some(format!("{} …", command_label(executable, fallback)))
    }
}

/// Some launchers put the complete command in argv[0]. Keep only a short
/// executable basename so standard mode cannot accidentally print arguments.
fn command_label(executable: &str, fallback: &str) -> String {
    let label = executable_label(executable);
    if label.is_empty() || label.starts_with('?') || label.starts_with('-') || label.contains('=') {
        fallback.to_string()
    } else {
        label
    }
}

fn executable_label(executable: &str) -> String {
    let base = std::path::Path::new(executable)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(executable);
    let first = base.split_whitespace().next().unwrap_or(base);
    util::truncate_chars(first, 80)
}

fn parse_stat(text: &str) -> Option<(u64, u64, u64)> {
    let close = text.rfind(')')?;
    let rest: Vec<&str> = text[close + 1..].split_whitespace().collect();
    if rest.len() < 20 {
        return None;
    }
    let utime = rest.get(11)?.parse().ok()?;
    let stime = rest.get(12)?.parse().ok()?;
    let starttime = rest.get(19)?.parse().ok()?;
    Some((utime, stime, starttime))
}

fn field(status: &str, key: &str) -> Option<String> {
    status
        .lines()
        .find_map(|line| line.strip_prefix(key))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn read_current_uid(ctx: &Context) -> Option<u32> {
    let status = ctx.read("/proc/self/status")?;
    field(&status, "Uid:").and_then(|uid| uid.split_whitespace().next()?.parse().ok())
}

fn read_boot_epoch(ctx: &Context) -> Option<u64> {
    let stat = ctx.read("/proc/stat")?;
    stat.lines()
        .find_map(|line| line.strip_prefix("btime "))
        .and_then(|value| value.trim().parse().ok())
}

fn privacy_user(ctx: &Context, uid: u32) -> String {
    if !ctx.privacy.reveal {
        return "<redacted>".to_string();
    }
    let passwd = ctx.cached("linux.passwd", || {
        let mut users = HashMap::new();
        if let Some(text) = ctx.read("/etc/passwd") {
            for line in text.lines() {
                let fields: Vec<&str> = line.split(':').collect();
                if fields.len() > 2 {
                    if let Ok(uid) = fields[2].parse::<u32>() {
                        users.insert(uid, fields[0].to_string());
                    }
                }
            }
        }
        users
    });
    passwd
        .get(&uid)
        .cloned()
        .unwrap_or_else(|| format!("uid {uid}"))
}

fn window_info(
    pid: u32,
    windows: &[WindowInfo],
    window_map: &HashMap<u32, Vec<usize>>,
) -> (Option<String>, Option<String>) {
    let indices = window_map.get(&pid);
    let Some(indices) = indices else {
        return (None, None);
    };
    let class = indices
        .iter()
        .filter_map(|index| windows.get(*index))
        .find_map(|window| window.class.clone());
    let title = indices
        .iter()
        .filter_map(|index| windows.get(*index))
        .next()
        .map(|window| window.title.clone());
    (class, title)
}

fn group_windows(windows: &[WindowInfo]) -> HashMap<u32, Vec<usize>> {
    let mut map: HashMap<u32, Vec<usize>> = HashMap::new();
    for (index, window) in windows.iter().enumerate() {
        if let Some(pid) = window.pid {
            map.entry(pid).or_default().push(index);
        }
    }
    map
}

fn read_windows(ctx: &Context, report: &mut Report) -> Vec<WindowInfo> {
    if let Some(text) = inventory::run_command("hyprctl", &["clients", "-j"]) {
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            if let Some(items) = value.as_array() {
                return items
                    .iter()
                    .filter_map(|item| parse_hypr_window(ctx, item))
                    .take(WINDOW_LIMIT)
                    .collect();
            }
        }
    }
    if let Some(text) = inventory::run_command("wmctrl", &["-lp"]) {
        let windows: Vec<WindowInfo> = text
            .lines()
            .filter_map(|line| parse_wmctrl_window(ctx, line))
            .take(WINDOW_LIMIT)
            .collect();
        if !windows.is_empty() {
            return windows;
        }
    }
    report.note(
        "window enumeration is unavailable (install hyprctl or wmctrl; process data is still available)",
    );
    Vec::new()
}

fn parse_hypr_window(ctx: &Context, item: &Value) -> Option<WindowInfo> {
    let id = item
        .get("address")
        .and_then(Value::as_str)
        .unwrap_or("window")
        .to_string();
    let title_raw = item.get("title").and_then(Value::as_str).unwrap_or("");
    let class = item
        .get("class")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let workspace = item.get("workspace").and_then(|workspace| {
        workspace
            .get("name")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| {
                workspace
                    .get("id")
                    .and_then(Value::as_i64)
                    .map(|value| value.to_string())
            })
    });
    let (x, y) = pair_i32(item.get("at"));
    let (width, height) = pair_u32(item.get("size"));
    let pid = item
        .get("pid")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok());
    let focused = item
        .get("focusHistoryID")
        .and_then(Value::as_i64)
        .is_some_and(|value| value == 0);
    Some(WindowInfo {
        id,
        title: util::sanitize_line(&ctx.privacy.title(title_raw)),
        class: class.clone().map(|value| util::sanitize_line(&value)),
        application: class,
        pid,
        workspace,
        monitor: item
            .get("monitor")
            .and_then(Value::as_i64)
            .map(|value| value.to_string()),
        x,
        y,
        width,
        height,
        refresh_hz: None,
        focused,
        mapped: item.get("mapped").and_then(Value::as_bool).unwrap_or(true),
        hidden: item.get("hidden").and_then(Value::as_bool).unwrap_or(false),
    })
}

fn parse_wmctrl_window(ctx: &Context, line: &str) -> Option<WindowInfo> {
    let mut parts = line.split_whitespace();
    let id = parts.next()?.to_string();
    let _desktop = parts.next()?;
    let pid = parts.next().and_then(|value| value.parse().ok());
    let _host = parts.next()?;
    let title = parts.collect::<Vec<_>>().join(" ");
    Some(WindowInfo {
        id,
        title: util::sanitize_line(&ctx.privacy.title(&title)),
        class: None,
        application: None,
        pid,
        workspace: None,
        monitor: None,
        x: None,
        y: None,
        width: None,
        height: None,
        refresh_hz: None,
        focused: false,
        mapped: true,
        hidden: false,
    })
}

fn pair_i32(value: Option<&Value>) -> (Option<i32>, Option<i32>) {
    let Some(items) = value.and_then(Value::as_array) else {
        return (None, None);
    };
    (
        items
            .first()
            .and_then(Value::as_i64)
            .and_then(|v| i32::try_from(v).ok()),
        items
            .get(1)
            .and_then(Value::as_i64)
            .and_then(|v| i32::try_from(v).ok()),
    )
}

fn pair_u32(value: Option<&Value>) -> (Option<u32>, Option<u32>) {
    let Some(items) = value.and_then(Value::as_array) else {
        return (None, None);
    };
    (
        items
            .first()
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok()),
        items
            .get(1)
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_proc_stat_with_spaces_in_name() {
        let text = "123 (my app) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27";
        let (utime, stime, start) = parse_stat(text).unwrap();
        assert_eq!(utime, 11);
        assert_eq!(stime, 12);
        assert_eq!(start, 19);
    }

    #[test]
    fn strips_arguments_embedded_in_argv0() {
        assert_eq!(executable_label("chromium --no-sandbox --foo"), "chromium");
        assert_eq!(executable_label("/opt/My App/bin"), "bin");
        assert_eq!(command_label("?panel=app", "chromium"), "chromium");
    }

    #[test]
    fn parses_hyprland_window() {
        let ctx = Context::new(crate::Level::Normal, crate::Privacy::standard(), 0, 100);
        let value: Value = serde_json::from_str(
            r#"{"address":"0x1","title":"Test","class":"kitty","pid":42,"workspace":{"id":1,"name":"1"},"monitor":0,"at":[1,2],"size":[800,600],"focusHistoryID":0,"mapped":true}"#,
        )
        .unwrap();
        let window = parse_hypr_window(&ctx, &value).unwrap();
        assert_eq!(window.pid, Some(42));
        assert_eq!(window.width, Some(800));
        assert!(window.focused);
    }
}

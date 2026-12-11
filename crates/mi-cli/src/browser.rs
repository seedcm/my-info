//! Best-effort browser launcher.
//!
//! The URL is always generated internally. No shell is used on Unix, and the
//! Windows path uses rundll32 rather than cmd.exe.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
const EXE_SUFFIXES: &[&str] = &["", ".exe", ".cmd", ".bat"];
#[cfg(not(target_os = "windows"))]
const EXE_SUFFIXES: &[&str] = &[""];

/// Open a URL. Returns false when no browser could be launched; the caller
/// should then print the URL.
pub fn open(url: &str, app_mode: bool, width: u32, height: u32) -> bool {
    if let Ok(custom) = std::env::var("MI_BROWSER") {
        if !custom.trim().is_empty() {
            return spawn_custom(custom.trim(), url, app_mode);
        }
    }
    if app_mode {
        for candidate in [
            "chromium",
            "chromium-browser",
            "google-chrome",
            "google-chrome-stable",
            "brave-browser",
            "microsoft-edge",
            "microsoft-edge-stable",
            "msedge",
            "chrome",
        ] {
            if let Some(program) = find_program(candidate) {
                let mut command = Command::new(program);
                command
                    .arg(format!("--app={url}"))
                    .arg(format!(
                        "--window-size={},{}",
                        width.max(320),
                        height.max(320)
                    ))
                    .arg("--no-first-run")
                    .arg("--no-default-browser-check")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                if command.spawn().is_ok() {
                    return true;
                }
            }
        }
    }

    open_default(url)
}

#[cfg(target_os = "windows")]
fn open_default(url: &str) -> bool {
    Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", url])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(target_os = "android")]
fn open_default(url: &str) -> bool {
    if let Some(program) = find_program("termux-open-url") {
        if Command::new(program).arg(url).spawn().is_ok() {
            return true;
        }
    }
    Command::new("am")
        .args(["start", "-a", "android.intent.action.VIEW", "-d", url])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(not(any(target_os = "windows", target_os = "android", target_env = "ohos")))]
fn open_default(url: &str) -> bool {
    if let Ok(browser) = std::env::var("BROWSER") {
        let first = browser.split(':').next().unwrap_or("").trim();
        if !first.is_empty() {
            let mut command = Command::new(first);
            if first.contains("%s") {
                command.arg(first.replace("%s", url));
            } else {
                command.arg(url);
            }
            command.stdout(Stdio::null()).stderr(Stdio::null());
            if command.spawn().is_ok() {
                return true;
            }
        }
    }
    for (program, args) in [
        ("xdg-open", vec![url]),
        ("gio", vec!["open", url]),
        ("sensible-browser", vec![url]),
        ("open", vec![url]),
    ] {
        if let Some(path) = find_program(program) {
            let mut command = Command::new(path);
            command
                .args(args)
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if command.spawn().is_ok() {
                return true;
            }
        }
    }
    false
}

#[cfg(target_env = "ohos")]
fn open_default(url: &str) -> bool {
    let _ = url;
    false
}

fn spawn_custom(program: &str, url: &str, app_mode: bool) -> bool {
    let mut command = Command::new(program);
    if app_mode {
        command.arg(format!("--app={url}"));
    } else {
        command.arg(url);
    }
    command.stdout(Stdio::null()).stderr(Stdio::null());
    command.spawn().is_ok()
}

fn find_program(name: &str) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if candidate.components().count() > 1 {
        for suffix in EXE_SUFFIXES {
            let path = PathBuf::from(format!("{name}{suffix}"));
            if is_executable(&path) {
                return Some(path);
            }
        }
        return None;
    }
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        for suffix in EXE_SUFFIXES {
            let candidate = directory.join(format!("{name}{suffix}"));
            if is_executable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

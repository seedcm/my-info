//! Filesystem, formatting and encoding helpers shared by all collectors.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Read a small text file and trim surrounding whitespace.
pub fn read_trimmed(path: impl AsRef<Path>) -> Option<String> {
    let text = std::fs::read_to_string(path.as_ref()).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Read a decimal `u64` from a file.
pub fn read_u64(path: impl AsRef<Path>) -> Option<u64> {
    read_trimmed(path)?.parse().ok()
}

/// Read a decimal `i64` from a file.
pub fn read_i64(path: impl AsRef<Path>) -> Option<i64> {
    read_trimmed(path)?.parse().ok()
}

/// Read a decimal `f64` from a file.
pub fn read_f64(path: impl AsRef<Path>) -> Option<f64> {
    read_trimmed(path)?.parse().ok()
}

/// Read a hexadecimal `u32` such as a PCI vendor ID.
pub fn read_hex_u32(path: impl AsRef<Path>) -> Option<u32> {
    let text = read_trimmed(path)?;
    u32::from_str_radix(text.trim_start_matches("0x"), 16).ok()
}

/// Read an integer and interpret non-zero as true.
pub fn read_bool01(path: impl AsRef<Path>) -> Option<bool> {
    read_u64(path).map(|value| value != 0)
}

/// List directory entries sorted by path.
pub fn list_dir(path: impl AsRef<Path>) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(path.as_ref()) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    paths
}

/// Basename of a symlink target, e.g. the driver name behind
/// `/sys/bus/pci/devices/0000:00:02.0/driver`.
pub fn symlink_basename(path: impl AsRef<Path>) -> Option<String> {
    let target = std::fs::read_link(path.as_ref()).ok()?;
    target.file_name()?.to_str().map(str::to_string)
}

/// Read at most `limit` bytes from a file.
pub fn read_binary_limited(path: impl AsRef<Path>, limit: usize) -> Option<Vec<u8>> {
    let mut file = File::open(path.as_ref()).ok()?;
    let mut buffer = Vec::with_capacity(limit.min(4096));
    file.by_ref()
        .take(limit as u64)
        .read_to_end(&mut buffer)
        .ok()?;
    Some(buffer)
}

/// Format a byte count using IEC units.
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else if value >= 10.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

/// Format a percentage with one decimal place.
pub fn format_percent(value: f32) -> String {
    format!("{value:.1}%")
}

/// Percentage of `part` in `total`, or `None` when `total` is zero.
pub fn percent(part: u64, total: u64) -> Option<f32> {
    if total == 0 {
        return None;
    }
    Some((part as f64 / total as f64 * 100.0) as f32)
}

/// Truncate a string to `max` characters, adding an ellipsis.
pub fn truncate_chars(value: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    if value.chars().count() <= max {
        return value.to_string();
    }
    let mut truncated: String = value.chars().take(max.saturating_sub(1)).collect();
    truncated.push('…');
    truncated
}

/// Decode the octal escapes used by `/proc/mounts` (\040, \011, \012 and
/// \134).
pub fn unescape_mount(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            let mut octal = String::new();
            while octal.len() < 3 {
                match chars.peek() {
                    Some(next @ '0'..='7') => {
                        octal.push(*next);
                        chars.next();
                    }
                    _ => break,
                }
            }
            if octal.len() == 3 {
                if let Ok(code) = u8::from_str_radix(&octal, 8) {
                    output.push(code as char);
                    continue;
                }
            }
            output.push('\\');
            output.push_str(&octal);
        } else {
            output.push(ch);
        }
    }
    output
}

/// Filesystems that do not represent a physical or network storage device.
pub fn is_pseudo_fs(fs_type: &str) -> bool {
    matches!(
        fs_type,
        "proc"
            | "sysfs"
            | "devtmpfs"
            | "devpts"
            | "tmpfs"
            | "cgroup"
            | "cgroup2"
            | "securityfs"
            | "pstore"
            | "debugfs"
            | "tracefs"
            | "bpf"
            | "configfs"
            | "fusectl"
            | "mqueue"
            | "hugetlbfs"
            | "autofs"
            | "rpc_pipefs"
            | "nfsd"
            | "binfmt_misc"
            | "selinuxfs"
            | "efivarfs"
            | "ramfs"
            | "rootfs"
            | "squashfs"
            | "nsfs"
            | "fuse.lxcfs"
            | "fuse.portal"
            | "fuse.gvfsd-fuse"
            | "fuse.sshfs"
    )
}

/// Case-insensitive substring search used for the `--filter` option.
pub fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    haystack
        .to_ascii_lowercase()
        .contains(&needle.to_ascii_lowercase())
}

/// Base64 (standard alphabet, with padding) used to pass a fixed PowerShell
/// script through `-EncodedCommand`.
pub fn base64_encode(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        output.push(ALPHABET[(b0 >> 2) as usize] as char);
        output.push(ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            output.push(ALPHABET[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            output.push('=');
        }
        if chunk.len() > 2 {
            output.push(ALPHABET[(b2 & 0x3f) as usize] as char);
        } else {
            output.push('=');
        }
    }
    output
}

/// Turn a possibly-untrusted string into a single-line value for terminal
/// output. Control characters are replaced with spaces.
pub fn sanitize_line(value: &str) -> String {
    value
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1.00 KiB");
        assert_eq!(format_bytes(1536), "1.50 KiB");
        assert_eq!(format_bytes(10 * 1024 * 1024), "10.0 MiB");
        assert_eq!(format_bytes(150 * 1024 * 1024), "150 MiB");
    }

    #[test]
    fn unescapes_mount_paths() {
        assert_eq!(unescape_mount("/media/My\\040Disk"), "/media/My Disk");
        assert_eq!(unescape_mount("/tmp/a\\011b"), "/tmp/a\tb");
        assert_eq!(unescape_mount("/plain"), "/plain");
    }

    #[test]
    fn encodes_base64() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"hello world"), "aGVsbG8gd29ybGQ=");
    }

    #[test]
    fn truncates_by_characters() {
        assert_eq!(truncate_chars("hello", 10), "hello");
        assert_eq!(truncate_chars("hello", 4), "hel…");
        assert_eq!(truncate_chars("你好世界", 3), "你好…");
    }

    #[test]
    fn detects_pseudo_filesystems() {
        assert!(is_pseudo_fs("proc"));
        assert!(is_pseudo_fs("efivarfs"));
        assert!(!is_pseudo_fs("ext4"));
        assert!(!is_pseudo_fs("btrfs"));
    }
}

//! 中文：隐私策略；默认完整显示本机信息，`--strict` 主动遮蔽。
//!
//! Privacy and redaction.
//!
//! The default policy shows complete local system and hardware values.
//! `--strict` is the explicit opt-in for sharing or recording a report; it
//! masks identifiers and paths. `--reveal` is kept for compatibility.
//!
//! | Value | standard | strict | `--reveal` |
//! | --- | --- | --- | --- |
//! | Serial numbers, UUIDs | shown | hidden | shown |
//! | MAC address | shown | hidden | shown |
//! | Hostname | shown | hidden | shown |
//! | IP address | shown | hidden | shown |
//! | Home directory in paths | shown | masked | shown |

/// Redaction policy strength.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PrivacyMode {
    /// Show complete local values (default).
    #[default]
    Standard,
    /// Hide identifiers, addresses and hostnames.
    Strict,
}

impl PrivacyMode {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "standard" | "default" | "normal" => Self::Standard,
            "strict" | "paranoid" => Self::Strict,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Strict => "strict",
        }
    }
}

/// The active privacy policy.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Privacy {
    pub mode: PrivacyMode,
    /// Compatibility flag: values are already complete in standard mode.
    pub reveal: bool,
}

impl Privacy {
    pub const fn standard() -> Self {
        Self {
            mode: PrivacyMode::Standard,
            reveal: false,
        }
    }

    pub const fn strict() -> Self {
        Self {
            mode: PrivacyMode::Strict,
            reveal: false,
        }
    }

    pub const fn with_reveal(mut self, reveal: bool) -> Self {
        self.reveal = reveal;
        self
    }

    /// Stable label included in reports.
    pub const fn label(self) -> &'static str {
        if self.reveal {
            "revealed"
        } else {
            self.mode.name()
        }
    }

    /// Serial numbers, UUIDs and other unique device identifiers.
    pub fn serial(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal || self.mode == PrivacyMode::Standard {
            value.to_string()
        } else {
            "<redacted>".to_string()
        }
    }

    /// Alias for [`Self::serial`].
    pub fn secret(&self, value: impl AsRef<str>) -> String {
        self.serial(value)
    }

    /// MAC addresses are shown in full in standard mode.
    pub fn mac(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal || self.mode == PrivacyMode::Standard {
            value.to_string()
        } else {
            "<redacted>".to_string()
        }
    }

    /// Hostnames are shown in full in standard mode.
    pub fn hostname(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal || self.mode == PrivacyMode::Standard {
            value.to_string()
        } else {
            "<redacted>".to_string()
        }
    }

    /// IP addresses are kept in standard mode and hidden in strict mode.
    pub fn ip(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal || self.mode == PrivacyMode::Standard {
            value.to_string()
        } else {
            "<redacted>".to_string()
        }
    }

    /// Mask the user-name component of home directories and Windows profiles.
    pub fn path(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref();
        if value.is_empty() || self.reveal || self.mode == PrivacyMode::Standard {
            return value.to_string();
        }
        redact_home_path(value)
    }

    /// Window titles are complete in standard mode; strict mode removes them.
    pub fn title(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal || self.mode == PrivacyMode::Standard {
            value.to_string()
        } else {
            "<redacted>".to_string()
        }
    }

    /// Free text that may contain an SSID, domain or user name.
    pub fn text(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal || self.mode == PrivacyMode::Standard {
            value.to_string()
        } else {
            "<redacted>".to_string()
        }
    }

    /// Windows PnP device IDs can embed a USB serial number in their instance
    /// segment. Keep the bus and the hardware ID, drop the instance path.
    pub fn device_id(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() || self.reveal || self.mode == PrivacyMode::Standard {
            return value.to_string();
        }
        let mut parts = value.split('\\');
        let Some(first) = parts.next() else {
            return "<redacted>".to_string();
        };
        let rest: Vec<&str> = parts.collect();
        if rest.is_empty() {
            return first.to_string();
        }
        let second = rest[0];
        if second.is_empty() {
            return first.to_string();
        }
        format!("{first}\\{second}\\<redacted>")
    }
}

fn redact_home_path(path: &str) -> String {
    let separator = if path.contains('\\') { '\\' } else { '/' };
    let parts: Vec<&str> = path.split(separator).collect();
    let mut output: Vec<String> = Vec::with_capacity(parts.len());
    let mut index = 0;
    while index < parts.len() {
        let part = parts[index];
        output.push(part.to_string());
        let lower = part.to_ascii_lowercase();
        if (lower == "home" || lower == "users")
            && index + 1 < parts.len()
            && !parts[index + 1].is_empty()
        {
            output.push("<redacted>".to_string());
            index += 2;
            continue;
        }
        index += 1;
    }
    output.join(&separator.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_shows_complete_values() {
        let privacy = Privacy::standard();
        assert_eq!(privacy.serial("SN123456"), "SN123456");
        assert_eq!(privacy.mac("aa:bb:cc:dd:ee:ff"), "aa:bb:cc:dd:ee:ff");
        assert_eq!(privacy.mac("AA-BB-CC-DD-EE-FF"), "AA-BB-CC-DD-EE-FF");
        assert_eq!(privacy.hostname("workstation"), "workstation");
        assert_eq!(
            privacy.title("/home/workstation/project"),
            "/home/workstation/project"
        );
        assert_eq!(privacy.ip("192.0.2.10"), "192.0.2.10");
        assert_eq!(privacy.path("/home/alice/projects"), "/home/alice/projects");
        assert_eq!(
            privacy.path("C:\\Users\\alice\\Desktop"),
            "C:\\Users\\alice\\Desktop"
        );
        assert_eq!(
            privacy.device_id("USB\\VID_1234&PID_5678\\SERIAL123"),
            "USB\\VID_1234&PID_5678\\SERIAL123"
        );
        assert_eq!(
            privacy.device_id("PCI\\VEN_8086&DEV_1234&SUBSYS_00000000&REV_01\\3&11583659&0&10"),
            "PCI\\VEN_8086&DEV_1234&SUBSYS_00000000&REV_01\\3&11583659&0&10"
        );
    }

    #[test]
    fn strict_hides_context() {
        let privacy = Privacy::strict();
        assert_eq!(privacy.serial("SN123456"), "<redacted>");
        assert_eq!(privacy.mac("aa:bb:cc:dd:ee:ff"), "<redacted>");
        assert_eq!(privacy.hostname("workstation"), "<redacted>");
        assert_eq!(privacy.ip("192.0.2.10"), "<redacted>");
        assert_eq!(privacy.text("my-wifi"), "<redacted>");
        assert_eq!(privacy.title("my-wifi"), "<redacted>");
    }

    #[test]
    fn reveal_keeps_everything() {
        let privacy = Privacy::standard().with_reveal(true);
        assert_eq!(privacy.label(), "revealed");
        assert_eq!(privacy.serial("SN123456"), "SN123456");
        assert_eq!(privacy.mac("aa:bb:cc:dd:ee:ff"), "aa:bb:cc:dd:ee:ff");
        assert_eq!(privacy.hostname("workstation"), "workstation");
        assert_eq!(privacy.ip("192.0.2.10"), "192.0.2.10");
        assert_eq!(privacy.path("/home/alice/x"), "/home/alice/x");
    }

    #[test]
    fn handles_empty_values() {
        let privacy = Privacy::standard();
        assert_eq!(privacy.serial(""), "");
        assert_eq!(privacy.mac("   "), "");
        assert_eq!(privacy.path(""), "");
    }
}

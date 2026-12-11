//! Privacy and redaction.
//!
//! The default policy hides values that identify a person, a specific device
//! or an installation. Hardware model names, driver names and health data are
//! kept because they are the point of the tool.
//!
//! | Value | standard | strict | `--reveal` |
//! | --- | --- | --- | --- |
//! | Serial numbers, UUIDs | hidden | hidden | shown |
//! | MAC address | OUI only | hidden | shown |
//! | Hostname | first character | hidden | shown |
//! | IP address | shown | hidden | shown |
//! | Home directory in paths | hidden | hidden | shown |

/// Redaction policy strength.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PrivacyMode {
    /// Hide identifiers but keep network and path context.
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
    /// Explicitly show raw identifiers. Requires an opt-in on the command line.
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
        if self.reveal {
            value.to_string()
        } else {
            "<redacted>".to_string()
        }
    }

    /// Alias for [`Self::serial`].
    pub fn secret(&self, value: impl AsRef<str>) -> String {
        self.serial(value)
    }

    /// MAC addresses: keep the vendor prefix in standard mode.
    pub fn mac(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal {
            return value.to_string();
        }
        if self.mode == PrivacyMode::Strict {
            return "<redacted>".to_string();
        }
        let separator = if value.contains('-') { '-' } else { ':' };
        let octets: Vec<&str> = value.split([':', '-']).collect();
        if octets.len() == 6 && octets.iter().all(|octet| octet.len() == 2) {
            format!(
                "{}{sep}{}{sep}{}{sep}**{sep}**{sep}**",
                octets[0],
                octets[1],
                octets[2],
                sep = separator
            )
        } else {
            "<redacted>".to_string()
        }
    }

    /// Hostnames: show only the first character in standard mode.
    pub fn hostname(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal {
            return value.to_string();
        }
        if self.mode == PrivacyMode::Strict {
            return "<redacted>".to_string();
        }
        let first = value.chars().next().unwrap_or('*');
        format!("{first}***")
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
        if value.is_empty() || self.reveal {
            return value.to_string();
        }
        redact_home_path(value)
    }

    /// Window titles can contain a project path, user name or host name. In
    /// standard mode keep the title useful while masking those tokens; strict
    /// mode removes the whole title and reveal mode keeps it.
    pub fn title(&self, value: impl AsRef<str>) -> String {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return String::new();
        }
        if self.reveal {
            return value.to_string();
        }
        if self.mode == PrivacyMode::Strict {
            return "<redacted>".to_string();
        }
        let mut output = self.path(value);
        for token in [
            std::env::var("USER").ok(),
            std::env::var("LOGNAME").ok(),
            std::env::var("USERNAME").ok(),
            std::env::var("COMPUTERNAME").ok(),
            std::env::var("HOSTNAME").ok(),
            std::fs::read_to_string("/etc/hostname")
                .ok()
                .map(|value| value.trim().to_string()),
        ]
        .into_iter()
        .flatten()
        {
            if token.chars().count() >= 3 {
                output = output.replace(&token, "<redacted>");
            }
        }
        output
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
        if value.is_empty() || self.reveal {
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
    fn standard_hides_identifiers() {
        let privacy = Privacy::standard();
        assert_eq!(privacy.serial("SN123456"), "<redacted>");
        assert_eq!(privacy.mac("aa:bb:cc:dd:ee:ff"), "aa:bb:cc:**:**:**");
        assert_eq!(privacy.mac("AA-BB-CC-DD-EE-FF"), "AA-BB-CC-**-**-**");
        assert_eq!(privacy.hostname("workstation"), "w***");
        assert!(
            privacy
                .title("/home/workstation/project")
                .contains("<redacted>")
        );
        assert_eq!(privacy.ip("192.0.2.10"), "192.0.2.10");
        assert_eq!(
            privacy.path("/home/alice/projects"),
            "/home/<redacted>/projects"
        );
        assert_eq!(
            privacy.path("C:\\Users\\alice\\Desktop"),
            "C:\\Users\\<redacted>\\Desktop"
        );
        assert_eq!(
            privacy.device_id("USB\\VID_1234&PID_5678\\SERIAL123"),
            "USB\\VID_1234&PID_5678\\<redacted>"
        );
        assert_eq!(
            privacy.device_id("PCI\\VEN_8086&DEV_1234&SUBSYS_00000000&REV_01\\3&11583659&0&10"),
            "PCI\\VEN_8086&DEV_1234&SUBSYS_00000000&REV_01\\<redacted>"
        );
    }

    #[test]
    fn strict_hides_context() {
        let privacy = Privacy::strict();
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

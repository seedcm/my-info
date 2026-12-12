//! 中文：信息域位集合、详细级别与参数映射。
//!
//! Information domains and detail levels.
//!
//! The CLI syntax follows the project specification:
//!
//! ```text
//! mi COMMAND MAIN... secondary... -flags...
//! ```
//!
//! * `COMMAND` is a domain name or an abbreviation (`cpu`, `mem`, `dev`, ...).
//! * `MAIN` is one or more groups of uppercase domain letters (`S`, `CM`, `AE`).
//! * `secondary` is one or more groups of lowercase render/behaviour letters
//!   (`j`, `dn`, `aw`).
//! * `-flags` are the conventional dashed options.

/// A set of information domains.
///
/// The representation is stable: consumers can rely on the JSON section names
/// (`system`, `cpu`, ...) rather than on bit positions.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Sections(u16);

impl Sections {
    pub const NONE: Self = Self(0);
    pub const SYSTEM: Self = Self(1 << 0);
    pub const CPU: Self = Self(1 << 1);
    pub const MEMORY: Self = Self(1 << 2);
    pub const GPU: Self = Self(1 << 3);
    pub const DISK: Self = Self(1 << 4);
    pub const NETWORK: Self = Self(1 << 5);
    pub const DISPLAY: Self = Self(1 << 6);
    pub const SENSOR: Self = Self(1 << 7);
    pub const BATTERY: Self = Self(1 << 8);
    pub const DEVICE: Self = Self(1 << 9);
    pub const DRIVER: Self = Self(1 << 10);
    pub const PROBLEM: Self = Self(1 << 11);
    pub const HEALTH: Self = Self(1 << 12);
    pub const APP: Self = Self(1 << 13);

    /// Every data section except health, which is derived.
    pub const DATA: Self = Self(0x2fff);
    /// Every section.
    pub const ALL: Self = Self(0x3fff);
    /// The curated set used by the explicit `summary` command.
    pub const SUMMARY: Self = Self(0x193f);
    /// System/hardware plus process tree for the focused `monitor` command.
    pub const MONITOR: Self =
        Self((1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 7) | (1 << 13));

    /// Build a set from raw bits. Unknown bits are ignored.
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits & Self::ALL.0)
    }

    pub const fn bits(self) -> u16 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// True when every bit of `other` is present.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// True when at least one bit in common.
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Number of selected domains.
    pub fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Iterate over the individual domain bits.
    pub fn iter(self) -> impl Iterator<Item = Sections> {
        const ALL: [Sections; 14] = [
            Sections::SYSTEM,
            Sections::CPU,
            Sections::MEMORY,
            Sections::GPU,
            Sections::DISK,
            Sections::NETWORK,
            Sections::DISPLAY,
            Sections::SENSOR,
            Sections::BATTERY,
            Sections::DEVICE,
            Sections::DRIVER,
            Sections::PROBLEM,
            Sections::HEALTH,
            Sections::APP,
        ];
        ALL.into_iter()
            .filter(move |section| self.intersects(*section))
    }

    /// Map a single uppercase parameter letter to a domain.
    pub fn from_letter(letter: char) -> Option<Self> {
        Some(match letter {
            'A' => Self::ALL,
            'S' => Self::SYSTEM,
            'C' => Self::CPU,
            'M' => Self::MEMORY,
            'G' => Self::GPU,
            'D' => Self::DISK,
            'N' => Self::NETWORK,
            'V' => Self::DISPLAY,
            'T' => Self::SENSOR,
            'B' => Self::BATTERY,
            'E' => Self::DEVICE,
            'R' => Self::DRIVER,
            'P' => Self::PROBLEM,
            'H' => Self::HEALTH,
            'W' => Self::APP,
            _ => return None,
        })
    }

    /// Parse an uppercase group such as `SCM`.
    pub fn parse_main(group: &str) -> std::result::Result<Self, char> {
        let mut sections = Self::NONE;
        for letter in group.chars() {
            let section = Self::from_letter(letter).ok_or(letter)?;
            sections.insert(section);
        }
        Ok(sections)
    }

    /// Parse a section name or alias (case-insensitive).
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim().to_ascii_lowercase();
        Some(match name.as_str() {
            "all" | "everything" => Self::ALL,
            "system" | "os" | "firmware" => Self::SYSTEM,
            "cpu" | "processor" | "proc" => Self::CPU,
            "memory" | "mem" | "ram" => Self::MEMORY,
            "gpu" | "graphics" | "video" | "vga" => Self::GPU,
            "disk" | "disks" | "storage" | "stor" | "drive" | "drives" => Self::DISK,
            "network" | "net" | "nic" | "networking" => Self::NETWORK,
            "display" | "displays" | "disp" | "screen" | "monitor" | "monitors" => Self::DISPLAY,
            "sensor" | "sensors" | "sens" | "temperature" | "temp" | "thermal" => Self::SENSOR,
            "battery" | "batteries" | "bat" | "power" => Self::BATTERY,
            "device" | "devices" | "dev" | "hardware" | "hw" => Self::DEVICE,
            "driver" | "drivers" | "drv" => Self::DRIVER,
            "problem" | "problems" | "prob" | "issue" | "issues" => Self::PROBLEM,
            "health" | "hlt" | "status" => Self::HEALTH,
            "app" | "apps" | "application" | "applications" | "process" | "processes" | "ps"
            | "task" | "tasks" | "window" | "windows" => Self::APP,
            _ => return None,
        })
    }

    /// Parse a comma-separated list of section names.
    pub fn parse_list(value: &str) -> std::result::Result<Self, String> {
        let mut sections = Self::NONE;
        for item in value.split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            let section = Self::from_name(item)
                .or_else(|| Self::parse_main(&item.to_ascii_uppercase()).ok())
                .ok_or_else(|| format!("unknown section '{item}'"))?;
            sections.insert(section);
        }
        Ok(sections)
    }

    /// Canonical comma-separated section names.
    pub fn names(self) -> Vec<&'static str> {
        self.iter().map(Self::name).collect()
    }

    /// Canonical name of a single-domain set. `ALL` is returned as `all`.
    pub const fn name(self) -> &'static str {
        if self.contains(Self::ALL) {
            return "all";
        }
        if self.0 == Self::SYSTEM.0 {
            "system"
        } else if self.0 == Self::CPU.0 {
            "cpu"
        } else if self.0 == Self::MEMORY.0 {
            "memory"
        } else if self.0 == Self::GPU.0 {
            "gpu"
        } else if self.0 == Self::DISK.0 {
            "disk"
        } else if self.0 == Self::NETWORK.0 {
            "network"
        } else if self.0 == Self::DISPLAY.0 {
            "display"
        } else if self.0 == Self::SENSOR.0 {
            "sensor"
        } else if self.0 == Self::BATTERY.0 {
            "battery"
        } else if self.0 == Self::DEVICE.0 {
            "device"
        } else if self.0 == Self::DRIVER.0 {
            "driver"
        } else if self.0 == Self::PROBLEM.0 {
            "problem"
        } else if self.0 == Self::HEALTH.0 {
            "health"
        } else if self.0 == Self::APP.0 {
            "app"
        } else {
            "custom"
        }
    }

    /// Human title used by renderers.
    pub const fn title(self) -> &'static str {
        if self.contains(Self::ALL) {
            return "All information";
        }
        if self.0 == Self::SYSTEM.0 {
            "System"
        } else if self.0 == Self::CPU.0 {
            "CPU"
        } else if self.0 == Self::MEMORY.0 {
            "Memory"
        } else if self.0 == Self::GPU.0 {
            "GPU"
        } else if self.0 == Self::DISK.0 {
            "Disks"
        } else if self.0 == Self::NETWORK.0 {
            "Network"
        } else if self.0 == Self::DISPLAY.0 {
            "Displays"
        } else if self.0 == Self::SENSOR.0 {
            "Sensors"
        } else if self.0 == Self::BATTERY.0 {
            "Battery"
        } else if self.0 == Self::DEVICE.0 {
            "Devices"
        } else if self.0 == Self::DRIVER.0 {
            "Drivers"
        } else if self.0 == Self::PROBLEM.0 {
            "Problems"
        } else if self.0 == Self::HEALTH.0 {
            "Health"
        } else if self.0 == Self::APP.0 {
            "Applications"
        } else {
            "Sections"
        }
    }

    /// Uppercase parameter letters for this set (`A` for all).
    pub fn letters(self) -> String {
        if self.contains(Self::ALL) {
            return "A".to_string();
        }
        let mut output = String::new();
        for (letter, section) in [
            ('S', Self::SYSTEM),
            ('C', Self::CPU),
            ('M', Self::MEMORY),
            ('G', Self::GPU),
            ('D', Self::DISK),
            ('N', Self::NETWORK),
            ('V', Self::DISPLAY),
            ('T', Self::SENSOR),
            ('B', Self::BATTERY),
            ('E', Self::DEVICE),
            ('R', Self::DRIVER),
            ('P', Self::PROBLEM),
            ('H', Self::HEALTH),
            ('W', Self::APP),
        ] {
            if self.intersects(section) {
                output.push(letter);
            }
        }
        output
    }
}

impl std::ops::BitOr for Sections {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl std::ops::BitOrAssign for Sections {
    fn bitor_assign(&mut self, rhs: Self) {
        self.insert(rhs);
    }
}

/// Amount of detail to collect and render.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Level {
    /// Headline values only.
    Brief,
    /// Default: useful values and tables.
    #[default]
    Normal,
    /// Extra fields and all rows.
    Detail,
    /// Everything, including diagnostic properties.
    All,
}

impl Level {
    pub fn from_letter(letter: char) -> Option<Self> {
        Some(match letter {
            'b' => Self::Brief,
            'd' => Self::Detail,
            'a' => Self::All,
            _ => return None,
        })
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "brief" | "summary" | "short" => Self::Brief,
            "normal" | "default" => Self::Normal,
            "detail" | "detailed" | "deep" => Self::Detail,
            "all" | "full" | "everything" => Self::All,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Brief => "brief",
            Self::Normal => "normal",
            Self::Detail => "detail",
            Self::All => "all",
        }
    }

    pub const fn rank(self) -> u8 {
        match self {
            Self::Brief => 0,
            Self::Normal => 1,
            Self::Detail => 2,
            Self::All => 3,
        }
    }

    pub const fn at_least(self, other: Self) -> bool {
        self.rank() >= other.rank()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_letters() {
        assert_eq!(
            Sections::parse_main("SCM").unwrap(),
            Sections::SYSTEM | Sections::CPU | Sections::MEMORY
        );
        assert!(Sections::parse_main("SCM").unwrap().contains(Sections::CPU));
        assert!(Sections::parse_main("A").unwrap().contains(Sections::ALL));
        assert_eq!(Sections::parse_main("X"), Err('X'));
        assert!(Sections::parse_main("W").unwrap().contains(Sections::APP));
    }

    #[test]
    fn maps_names_and_letters() {
        for (letter, name) in [
            ('S', "system"),
            ('C', "cpu"),
            ('M', "memory"),
            ('G', "gpu"),
            ('D', "disk"),
            ('N', "network"),
            ('V', "display"),
            ('T', "sensor"),
            ('B', "battery"),
            ('E', "device"),
            ('R', "driver"),
            ('P', "problem"),
            ('H', "health"),
            ('W', "app"),
        ] {
            let section = Sections::from_letter(letter).unwrap();
            assert_eq!(section.name(), name);
            assert_eq!(Sections::from_name(name), Some(section));
            assert_eq!(section.letters(), letter.to_string());
        }
    }

    #[test]
    fn serializes_sets() {
        let sections = Sections::SYSTEM | Sections::CPU | Sections::PROBLEM;
        assert_eq!(sections.letters(), "SCP");
        assert_eq!(sections.names(), vec!["system", "cpu", "problem"]);
        assert_eq!(Sections::ALL.letters(), "A");
        assert_eq!(Sections::ALL.names().len(), 14);
    }

    #[test]
    fn parses_section_lists() {
        assert_eq!(
            Sections::parse_list("cpu, network,GPU").unwrap(),
            Sections::CPU | Sections::NETWORK | Sections::GPU
        );
        assert_eq!(
            Sections::parse_list("SCM").unwrap(),
            Sections::SYSTEM | Sections::CPU | Sections::MEMORY
        );
        assert!(Sections::parse_list("nope").is_err());
        assert_eq!(Sections::parse_list(""), Ok(Sections::NONE));
    }

    #[test]
    fn levels_parse() {
        assert_eq!(Level::from_letter('b'), Some(Level::Brief));
        assert_eq!(Level::from_letter('d'), Some(Level::Detail));
        assert_eq!(Level::from_name("full"), Some(Level::All));
        assert!(Level::All.at_least(Level::Detail));
        assert!(!Level::Brief.at_least(Level::Normal));
    }
}

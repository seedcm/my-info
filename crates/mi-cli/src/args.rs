//! Command-line grammar.
//!
//! ```text
//! mi COMMAND MAIN... secondary... -flags...
//! ```
//!
//! * COMMAND is a domain or an abbreviation.
//! * MAIN is one or more groups of uppercase section letters.
//! * secondary is one or more groups of lowercase render/behaviour letters.
//! * dashed flags are the conventional options.

use std::path::PathBuf;

use mi_core::render::Format;
use mi_core::{Level, PrivacyMode, Sections};

use crate::app::{AppError, Result};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorChoice {
    #[default]
    Auto,
    Always,
    Never,
}

impl ColorChoice {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "auto" => Self::Auto,
            "always" | "yes" | "on" => Self::Always,
            "never" | "no" | "off" => Self::Never,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Command {
    #[default]
    Summary,
    All,
    System,
    Cpu,
    Memory,
    Gpu,
    Disk,
    Network,
    Display,
    Sensor,
    Battery,
    Device,
    Driver,
    Problem,
    Health,
    Serve,
    Ui,
    Watch,
    Export,
    Caps,
    Config,
    Version,
    Help,
    SelfTest,
    License,
}

impl Command {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "summary" | "sum" | "overview" => Self::Summary,
            "all" | "everything" | "full" => Self::All,
            "system" | "sys" | "os" => Self::System,
            "cpu" | "processor" | "proc" => Self::Cpu,
            "memory" | "mem" | "ram" => Self::Memory,
            "gpu" | "graphics" | "video" => Self::Gpu,
            "disk" | "disks" | "storage" | "stor" | "drive" | "drives" => Self::Disk,
            "network" | "net" | "nic" => Self::Network,
            "display" | "displays" | "disp" | "screen" | "monitor" | "monitors" => Self::Display,
            "sensor" | "sensors" | "sens" | "temp" | "thermal" => Self::Sensor,
            "battery" | "batteries" | "bat" => Self::Battery,
            "device" | "devices" | "dev" | "hardware" | "hw" => Self::Device,
            "driver" | "drivers" | "drv" => Self::Driver,
            "problem" | "problems" | "prob" | "prb" | "issue" | "issues" => Self::Problem,
            "health" | "hlt" | "check" => Self::Health,
            "serve" | "srv" | "server" => Self::Serve,
            "ui" | "gui" | "window" | "windows" | "win" => Self::Ui,
            "watch" | "mon" => Self::Watch,
            "export" | "exp" => Self::Export,
            "caps" | "cap" | "features" => Self::Caps,
            "config" | "cfg" | "settings" => Self::Config,
            "version" | "ver" => Self::Version,
            "help" | "h" | "?" => Self::Help,
            "selftest" | "self-test" | "test" => Self::SelfTest,
            "license" | "lic" => Self::License,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::All => "all",
            Self::System => "system",
            Self::Cpu => "cpu",
            Self::Memory => "memory",
            Self::Gpu => "gpu",
            Self::Disk => "disk",
            Self::Network => "network",
            Self::Display => "display",
            Self::Sensor => "sensor",
            Self::Battery => "battery",
            Self::Device => "device",
            Self::Driver => "driver",
            Self::Problem => "problem",
            Self::Health => "health",
            Self::Serve => "serve",
            Self::Ui => "ui",
            Self::Watch => "watch",
            Self::Export => "export",
            Self::Caps => "caps",
            Self::Config => "config",
            Self::Version => "version",
            Self::Help => "help",
            Self::SelfTest => "selftest",
            Self::License => "license",
        }
    }

    pub const fn default_sections(self) -> Sections {
        match self {
            Self::Summary => Sections::SUMMARY,
            Self::All | Self::Serve | Self::Ui | Self::Watch | Self::Export => Sections::ALL,
            Self::System => Sections::SYSTEM,
            Self::Cpu => Sections::CPU,
            Self::Memory => Sections::MEMORY,
            Self::Gpu => Sections::GPU,
            Self::Disk => Sections::DISK,
            Self::Network => Sections::NETWORK,
            Self::Display => Sections::DISPLAY,
            Self::Sensor => Sections::SENSOR,
            Self::Battery => Sections::BATTERY,
            Self::Device => Sections::DEVICE,
            Self::Driver => Sections::DRIVER,
            Self::Problem => Sections::PROBLEM,
            Self::Health => Sections::HEALTH,
            Self::Caps
            | Self::Config
            | Self::Version
            | Self::Help
            | Self::SelfTest
            | Self::License => Sections::NONE,
        }
    }

    pub const fn is_data(self) -> bool {
        matches!(
            self,
            Self::Summary
                | Self::All
                | Self::System
                | Self::Cpu
                | Self::Memory
                | Self::Gpu
                | Self::Disk
                | Self::Network
                | Self::Display
                | Self::Sensor
                | Self::Battery
                | Self::Device
                | Self::Driver
                | Self::Problem
                | Self::Health
                | Self::Watch
                | Self::Export
        )
    }

    pub const fn is_server(self) -> bool {
        matches!(self, Self::Serve | Self::Ui)
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Summary => "short overview of the most useful sections (default)",
            Self::All => "all available information",
            Self::System => "operating system, firmware and board",
            Self::Cpu => "processor model, topology and frequencies",
            Self::Memory => "RAM, swap and memory modules",
            Self::Gpu => "graphics adapters and drivers",
            Self::Disk => "block devices, partitions and usage",
            Self::Network => "interfaces, IP addresses and traffic",
            Self::Display => "monitors, connectors and resolutions",
            Self::Sensor => "temperatures, fans, voltages and power",
            Self::Battery => "AC state and battery information",
            Self::Device => "PCI, USB, platform and ACPI devices (including unbound)",
            Self::Driver => "loaded kernel modules and bound drivers",
            Self::Problem => "unbound, unknown, faulty or hot hardware",
            Self::Health => "aggregated health and checks",
            Self::Serve => "run the JSON API and dashboard server",
            Self::Ui => "open one or more dashboard windows",
            Self::Watch => "refresh a view in the terminal",
            Self::Export => "write a report to a file",
            Self::Caps => "show sections and features available on this platform",
            Self::Config => "show or initialise the configuration",
            Self::Version => "show the version",
            Self::Help => "show help",
            Self::SelfTest => "run internal checks",
            Self::License => "show the license",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Args {
    pub command: Command,
    pub sections: Sections,
    pub level: Option<Level>,
    pub format: Option<Format>,
    pub privacy: Option<PrivacyMode>,
    pub color: Option<ColorChoice>,
    pub reveal: bool,
    pub refresh: Option<u64>,
    pub output: Option<PathBuf>,
    pub filter: Option<String>,
    pub limit: Option<usize>,
    pub port: Option<u16>,
    pub bind: Option<String>,
    pub token: Option<String>,
    pub allow_origin: Option<String>,
    pub cache_ttl_ms: Option<u64>,
    pub rate_limit: Option<u32>,
    pub cpu_sample_ms: Option<u64>,
    pub device_limit: Option<usize>,
    pub panels: Vec<String>,
    pub app_mode: Option<bool>,
    pub window_size: Option<(u32, u32)>,
    pub open: Option<bool>,
    pub quiet: bool,
    pub verbose: bool,
    pub compact: bool,
    pub watch: bool,
    pub config_path: Option<PathBuf>,
    pub no_config: bool,
    pub init: bool,
    pub force: bool,
    pub help: bool,
    pub version: bool,
    pub topic: Option<String>,
    pub title: Option<String>,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            command: Command::Summary,
            sections: Sections::ALL,
            level: None,
            format: None,
            privacy: None,
            color: None,
            reveal: false,
            refresh: None,
            output: None,
            filter: None,
            limit: None,
            port: None,
            bind: None,
            token: None,
            allow_origin: None,
            cache_ttl_ms: None,
            rate_limit: None,
            cpu_sample_ms: None,
            device_limit: None,
            panels: Vec::new(),
            app_mode: None,
            window_size: None,
            open: None,
            quiet: false,
            verbose: false,
            compact: false,
            watch: false,
            config_path: None,
            no_config: false,
            init: false,
            force: false,
            help: false,
            version: false,
            topic: None,
            title: None,
        }
    }
}

#[derive(Default)]
struct Selection {
    format: Option<Format>,
    level: Option<Level>,
    sections: Option<Sections>,
}

impl Args {
    pub fn parse<I>(raw: I) -> Result<Self>
    where
        I: IntoIterator<Item = String>,
    {
        let raw: Vec<String> = raw.into_iter().collect();
        let mut args = Args::default();
        let mut command: Option<Command> = None;
        let mut main_sections = Sections::NONE;
        let mut main_seen = false;
        let mut selection = Selection::default();
        let mut watch = false;
        let mut index = 0;
        let mut end_of_options = false;

        while index < raw.len() {
            let token = raw[index].clone();
            if !end_of_options && token == "--" {
                end_of_options = true;
                index += 1;
                continue;
            }
            if !end_of_options && token.starts_with("--") {
                let body = &token[2..];
                let (name, inline) = match body.split_once('=') {
                    Some((name, value)) => (name, Some(value.to_string())),
                    None => (body, None),
                };
                apply_long(&mut args, name, inline, &raw, &mut index, &mut selection)?;
                index += 1;
                continue;
            }
            if !end_of_options && token.starts_with('-') && token.len() > 1 {
                apply_short(&mut args, &token, &raw, &mut index, &mut selection)?;
                index += 1;
                continue;
            }

            if command.is_none() {
                if let Some(parsed) = Command::from_name(&token) {
                    command = Some(parsed);
                    index += 1;
                    continue;
                }
            }
            if command == Some(Command::Help) && args.topic.is_none() {
                args.topic = Some(token);
                index += 1;
                continue;
            }
            if command.is_some() && token.chars().count() > 1 {
                if let Some(section) = Sections::from_name(&token) {
                    main_sections.insert(section);
                    main_seen = true;
                    index += 1;
                    continue;
                }
            }
            if token.chars().all(|ch| ch.is_ascii_uppercase())
                && (1..=8).contains(&token.chars().count())
            {
                let sections = Sections::parse_main(&token).map_err(|letter| {
                    AppError::usage(format!(
                        "unknown main parameter '{letter}'. Valid: A S C M G D N V T B E R P H"
                    ))
                })?;
                main_sections.insert(sections);
                main_seen = true;
                index += 1;
                continue;
            }
            if command.is_none()
                && token.chars().all(|ch| ch.is_ascii_lowercase())
                && token.chars().count() > 2
            {
                return Err(AppError::usage(format!("unknown command '{token}'")));
            }
            if token.chars().all(|ch| ch.is_ascii_lowercase())
                && (1..=8).contains(&token.chars().count())
            {
                apply_secondary(&mut args, &token, &mut selection, &mut watch)?;
                index += 1;
                continue;
            }
            if command.is_some() && Command::from_name(&token).is_some() {
                return Err(AppError::usage("only one command can be specified"));
            }
            return Err(AppError::usage(format!("unknown argument '{token}'")));
        }

        let command = command.unwrap_or(if main_seen {
            Command::All
        } else {
            Command::Summary
        });
        let selected_sections = selection.sections.unwrap_or_else(|| {
            if main_seen {
                main_sections
            } else {
                command.default_sections()
            }
        });
        if args.help || args.version {
            args.command = command;
            args.sections = selected_sections;
            args.level = selection.level;
            args.format = selection.format;
            return Ok(args);
        }

        let default_brief = command == Command::Summary;
        args.command = command;
        args.sections = selected_sections;
        args.level = selection.level.or(if default_brief {
            Some(Level::Brief)
        } else {
            None
        });
        args.format = selection.format;
        args.watch = watch || args.watch || command == Command::Watch;

        if args.init {
            args.command = Command::Config;
            args.init = true;
        }
        validate(&args)?;
        Ok(args)
    }
}

fn apply_long(
    args: &mut Args,
    name: &str,
    inline: Option<String>,
    raw: &[String],
    index: &mut usize,
    selection: &mut Selection,
) -> Result<()> {
    let format = &mut selection.format;
    let level = &mut selection.level;
    let mut value = |name: &str| -> Result<String> {
        if let Some(value) = &inline {
            return Ok(value.clone());
        }
        *index += 1;
        raw.get(*index)
            .cloned()
            .ok_or_else(|| AppError::usage(format!("option --{name} requires a value")))
    };

    match name {
        "help" => args.help = true,
        "version" => args.version = true,
        "json" => set_format(format, Format::Json)?,
        "csv" => set_format(format, Format::Csv)?,
        "markdown" => set_format(format, Format::Markdown)?,
        "html" => set_format(format, Format::Html)?,
        "text" => set_format(format, Format::Text)?,
        "plain" => set_format(format, Format::Plain)?,
        "format" => {
            let value = value("format")?;
            set_format(
                format,
                Format::from_name(&value)
                    .ok_or_else(|| AppError::usage(format!("unknown format '{value}'")))?,
            )?;
        }
        "level" => {
            let value = value("level")?;
            set_level(
                level,
                Level::from_name(&value)
                    .ok_or_else(|| AppError::usage(format!("unknown level '{value}'")))?,
            )?;
        }
        "brief" => set_level(level, Level::Brief)?,
        "detail" => set_level(level, Level::Detail)?,
        "all" => set_level(level, Level::All)?,
        "no-color" => args.color = Some(ColorChoice::Never),
        "color" => {
            let value = value("color")?;
            args.color = Some(
                ColorChoice::from_name(&value)
                    .ok_or_else(|| AppError::usage(format!("unknown color mode '{value}'")))?,
            );
        }
        "quiet" => args.quiet = true,
        "verbose" => args.verbose = true,
        "compact" => args.compact = true,
        "strict" => args.privacy = Some(PrivacyMode::Strict),
        "reveal" => args.reveal = true,
        "watch" => args.watch = true,
        "refresh" => args.refresh = Some(parse_u64(&value("refresh")?, "refresh")?),
        "output" => args.output = Some(PathBuf::from(value("output")?)),
        "filter" => args.filter = Some(value("filter")?),
        "limit" => args.limit = Some(parse_u64(&value("limit")?, "limit")? as usize),
        "port" => {
            let port = parse_u64(&value("port")?, "port")?;
            if port > u16::MAX as u64 {
                return Err(AppError::usage("port must be 0-65535"));
            }
            args.port = Some(port as u16);
        }
        "bind" => args.bind = Some(value("bind")?),
        "token" => args.token = Some(value("token")?),
        "allow-origin" => args.allow_origin = Some(value("allow-origin")?),
        "cache-ttl" => args.cache_ttl_ms = Some(parse_u64(&value("cache-ttl")?, "cache-ttl")?),
        "rate-limit" => {
            args.rate_limit = Some(parse_u64(&value("rate-limit")?, "rate-limit")? as u32)
        }
        "cpu-sample-ms" => {
            args.cpu_sample_ms = Some(parse_u64(&value("cpu-sample-ms")?, "cpu-sample-ms")?)
        }
        "device-limit" => {
            args.device_limit = Some(parse_u64(&value("device-limit")?, "device-limit")? as usize)
        }
        "sections" => {
            let value = value("sections")?;
            let sections = Sections::parse_list(&value)
                .map_err(|message| AppError::usage(format!("invalid --sections: {message}")))?;
            selection.sections = Some(sections);
        }
        "privacy" => {
            let value = value("privacy")?;
            args.privacy = Some(
                PrivacyMode::from_name(&value)
                    .ok_or_else(|| AppError::usage(format!("unknown privacy mode '{value}'")))?,
            );
        }
        "panel" => args.panels.push(value("panel")?),
        "app" => args.app_mode = Some(true),
        "no-app" => args.app_mode = Some(false),
        "window-size" => args.window_size = Some(parse_window_size(&value("window-size")?)?),
        "open" => args.open = Some(true),
        "no-open" => args.open = Some(false),
        "title" => args.title = Some(truncate(value("title")?, 80)),
        "config" => args.config_path = Some(PathBuf::from(value("config")?)),
        "no-config" => args.no_config = true,
        "init" => args.init = true,
        "force" => args.force = true,
        _ => return Err(AppError::usage(format!("unknown option '--{name}'"))),
    }
    Ok(())
}

fn apply_short(
    args: &mut Args,
    token: &str,
    raw: &[String],
    index: &mut usize,
    selection: &mut Selection,
) -> Result<()> {
    let format = &mut selection.format;
    let level = &mut selection.level;
    let chars: Vec<char> = token[1..].chars().collect();
    let mut position = 0;
    while position < chars.len() {
        let flag = chars[position];
        match flag {
            'h' => args.help = true,
            'V' => args.version = true,
            'j' => set_format(format, Format::Json)?,
            'c' => set_format(format, Format::Csv)?,
            'm' => set_format(format, Format::Markdown)?,
            'n' => args.color = Some(ColorChoice::Never),
            'q' => args.quiet = true,
            'v' => args.verbose = true,
            'w' => args.watch = true,
            's' => args.privacy = Some(PrivacyMode::Strict),
            'r' => args.reveal = true,
            'd' => set_level(level, Level::Detail)?,
            'a' => set_level(level, Level::All)?,
            'b' | 'p' | 't' | 'o' | 'i' | 'f' | 'L' => {
                let rest: String = chars[position + 1..].iter().collect();
                let value = if rest.is_empty() {
                    *index += 1;
                    raw.get(*index).cloned().ok_or_else(|| {
                        AppError::usage(format!("option -{flag} requires a value"))
                    })?
                } else {
                    rest
                };
                match flag {
                    'b' => args.bind = Some(value),
                    'p' => {
                        let port = parse_u64(&value, "port")?;
                        if port > u16::MAX as u64 {
                            return Err(AppError::usage("port must be 0-65535"));
                        }
                        args.port = Some(port as u16);
                    }
                    't' => args.token = Some(value),
                    'o' => args.output = Some(PathBuf::from(value)),
                    'i' => args.refresh = Some(parse_u64(&value, "refresh")?),
                    'f' => args.filter = Some(value),
                    'L' => args.limit = Some(parse_u64(&value, "limit")? as usize),
                    _ => unreachable!(),
                }
                return Ok(());
            }
            _ => return Err(AppError::usage(format!("unknown option '-{flag}'"))),
        }
        position += 1;
    }
    Ok(())
}

fn apply_secondary(
    args: &mut Args,
    group: &str,
    selection: &mut Selection,
    watch: &mut bool,
) -> Result<()> {
    let format = &mut selection.format;
    let level = &mut selection.level;
    for letter in group.chars() {
        match letter {
            'j' => set_format(format, Format::Json)?,
            'c' => set_format(format, Format::Csv)?,
            'm' => set_format(format, Format::Markdown)?,
            'h' => set_format(format, Format::Html)?,
            't' => set_format(format, Format::Text)?,
            'p' => set_format(format, Format::Plain)?,
            'b' => set_level(level, Level::Brief)?,
            'd' => set_level(level, Level::Detail)?,
            'a' => set_level(level, Level::All)?,
            'n' => args.color = Some(ColorChoice::Never),
            'q' => args.quiet = true,
            'v' => args.verbose = true,
            'w' => *watch = true,
            's' => args.privacy = Some(PrivacyMode::Strict),
            'r' => args.reveal = true,
            _ => {
                return Err(AppError::usage(format!(
                    "unknown secondary parameter '{letter}'. Valid: j c m h t p b d a n q v w s r"
                )));
            }
        }
    }
    Ok(())
}

fn set_format(slot: &mut Option<Format>, format: Format) -> Result<()> {
    if let Some(existing) = slot {
        if *existing != format {
            return Err(AppError::usage(format!(
                "conflicting output formats: {} and {}",
                existing.name(),
                format.name()
            )));
        }
    }
    *slot = Some(format);
    Ok(())
}

fn set_level(slot: &mut Option<Level>, level: Level) -> Result<()> {
    if let Some(existing) = slot {
        if *existing != level {
            return Err(AppError::usage(format!(
                "conflicting detail levels: {} and {}",
                existing.name(),
                level.name()
            )));
        }
    }
    *slot = Some(level);
    Ok(())
}

fn parse_u64(value: &str, name: &str) -> Result<u64> {
    value
        .trim()
        .parse()
        .map_err(|_| AppError::usage(format!("{name} must be a number")))
}

fn parse_window_size(value: &str) -> Result<(u32, u32)> {
    let (width, height) = value
        .split_once(['x', 'X'])
        .ok_or_else(|| AppError::usage("window size must look like 520x820"))?;
    let width = width
        .parse()
        .map_err(|_| AppError::usage("window width must be a number"))?;
    let height = height
        .parse()
        .map_err(|_| AppError::usage("window height must be a number"))?;
    Ok((width, height))
}

fn truncate(value: String, max: usize) -> String {
    if value.chars().count() <= max {
        value
    } else {
        value.chars().take(max).collect()
    }
}

fn validate(args: &Args) -> Result<()> {
    if args.reveal && args.privacy == Some(PrivacyMode::Strict) {
        return Err(AppError::usage("--strict and --reveal cannot be combined"));
    }
    if args.command.is_server() && args.output.is_some() {
        return Err(AppError::usage("serve/ui cannot be combined with --output"));
    }
    if (args.command.is_server()
        || matches!(
            args.command,
            Command::Config
                | Command::Version
                | Command::Help
                | Command::Caps
                | Command::SelfTest
                | Command::License
        ))
        && args.watch
    {
        return Err(AppError::usage(
            "--watch only applies to information commands",
        ));
    }
    if args.command == Command::Export && args.watch {
        return Err(AppError::usage("export cannot be combined with --watch"));
    }
    if args.watch {
        if let Some(format) = args.format {
            if !matches!(format, Format::Text | Format::Plain) {
                return Err(AppError::usage(
                    "watch mode supports text or plain output only",
                ));
            }
        }
        if args.output.is_some() {
            return Err(AppError::usage("watch mode cannot write to a file"));
        }
    }
    if args.command == Command::Serve && args.open == Some(true) {
        // Allowed: --open starts a browser after the server is ready.
    }
    if let Some(limit) = args.limit {
        if limit == 0 {
            return Err(AppError::usage("--limit must be greater than zero"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args> {
        Args::parse(args.iter().map(|value| value.to_string()))
    }

    #[test]
    fn parses_spec_examples() {
        let args = parse(&["cpu", "CD", "jd", "-n"]).unwrap();
        assert_eq!(args.command, Command::Cpu);
        assert_eq!(args.sections, Sections::CPU | Sections::DISK);
        assert_eq!(args.format, Some(Format::Json));
        assert_eq!(args.level, Some(Level::Detail));
        assert_eq!(args.color, Some(ColorChoice::Never));

        let args = parse(&["dev", "a"]).unwrap();
        assert_eq!(args.command, Command::Device);
        assert_eq!(args.sections, Sections::DEVICE);
        assert_eq!(args.level, Some(Level::All));
    }

    #[test]
    fn defaults_to_summary() {
        let args = parse(&[]).unwrap();
        assert_eq!(args.command, Command::Summary);
        assert_eq!(args.sections, Sections::SUMMARY);
        assert_eq!(args.level, Some(Level::Brief));
    }

    #[test]
    fn reports_unknown_command_instead_of_secondary_letters() {
        let error = parse(&["nonsense"]).unwrap_err().to_string();
        assert!(error.contains("unknown command"), "{error}");
    }

    #[test]
    fn domain_names_select_sections_after_a_command() {
        let args = parse(&["watch", "disk", "-i", "1"]).unwrap();
        assert_eq!(args.command, Command::Watch);
        assert_eq!(args.sections, Sections::DISK);
        assert_eq!(args.refresh, Some(1));
        assert!(args.watch);

        let args = parse(&["export", "cpu", "memory", "-o", "report.json"]).unwrap();
        assert_eq!(args.command, Command::Export);
        assert_eq!(args.sections, Sections::CPU | Sections::MEMORY);
    }

    #[test]
    fn uppercase_selects_sections() {
        let args = parse(&["C", "D"]).unwrap();
        assert_eq!(args.command, Command::All);
        assert_eq!(args.sections, Sections::CPU | Sections::DISK);
    }

    #[test]
    fn rejects_conflicts() {
        assert!(parse(&["cpu", "j", "c"]).is_err());
        assert!(parse(&["cpu", "b", "d"]).is_err());
        assert!(parse(&["serve", "-w"]).is_err());
        assert!(parse(&["--strict", "--reveal"]).is_err());
    }

    #[test]
    fn parses_options_with_values() {
        let args = parse(&["serve", "-p", "9000", "--bind=0.0.0.0", "--token", "secret"]).unwrap();
        assert_eq!(args.command, Command::Serve);
        assert_eq!(args.port, Some(9000));
        assert_eq!(args.bind.as_deref(), Some("0.0.0.0"));
        assert_eq!(args.token.as_deref(), Some("secret"));
    }
}

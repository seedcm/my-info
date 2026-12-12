//! 中文：配置文件、环境变量与 CLI 的优先级。
//!
//! Configuration file, environment and CLI precedence.

use std::net::IpAddr;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::json;

use mi_core::render::Format;
use mi_core::{Language, Level, PrivacyMode};

use crate::app::{AppError, Result};
use crate::args::{Args, ColorChoice};

#[derive(Debug, Clone)]
pub struct Settings {
    pub format: Option<Format>,
    pub level: Level,
    pub color: ColorChoice,
    pub privacy: PrivacyMode,
    pub language: Language,
    pub refresh_seconds: u64,
    pub cpu_sample_ms: u64,
    pub device_limit: usize,
    pub token: Option<String>,
    pub server: ServerSettings,
    pub ui: UiSettings,
}

#[derive(Debug, Clone)]
pub struct ServerSettings {
    pub port: u16,
    pub bind: IpAddr,
    pub allow_origin: Option<String>,
    pub cache_ttl_ms: u64,
    pub rate_limit_per_min: u32,
}

#[derive(Debug, Clone)]
pub struct UiSettings {
    pub panels: Vec<String>,
    pub app_mode: bool,
    pub window_width: u32,
    pub window_height: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            format: None,
            level: Level::Normal,
            color: ColorChoice::Auto,
            privacy: PrivacyMode::Standard,
            language: Language::Auto,
            refresh_seconds: 2,
            cpu_sample_ms: 120,
            device_limit: 100_000,
            token: None,
            server: ServerSettings {
                port: 8787,
                bind: IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
                allow_origin: None,
                cache_ttl_ms: 1500,
                rate_limit_per_min: 120,
            },
            ui: UiSettings {
                panels: Vec::new(),
                app_mode: true,
                window_width: 520,
                window_height: 820,
            },
        }
    }
}

pub struct LoadedConfig {
    pub settings: Settings,
    pub path: PathBuf,
    pub exists: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct FileConfig {
    format: Option<String>,
    level: Option<String>,
    color: Option<String>,
    privacy: Option<String>,
    lang: Option<String>,
    refresh_seconds: Option<u64>,
    cpu_sample_ms: Option<u64>,
    device_limit: Option<usize>,
    server: FileServer,
    ui: FileUi,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct FileServer {
    port: Option<u16>,
    bind: Option<String>,
    allow_origin: Option<String>,
    cache_ttl_ms: Option<u64>,
    rate_limit_per_min: Option<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct FileUi {
    panels: Option<Vec<String>>,
    app_mode: Option<bool>,
    window_width: Option<u32>,
    window_height: Option<u32>,
}

impl Settings {
    pub fn load(args: &Args) -> Result<LoadedConfig> {
        let path = config_path(args);
        let exists = path.exists();
        let mut settings = Settings::default();

        if !args.no_config && exists {
            let text = std::fs::read_to_string(&path).map_err(|error| {
                AppError::runtime(format!("cannot read {}: {error}", path.display()))
            })?;
            let file: FileConfig = serde_json::from_str(&text).map_err(|error| {
                AppError::runtime(format!("invalid config {}: {error}", path.display()))
            })?;
            merge_file(&mut settings, file)?;
        }

        apply_environment(&mut settings)?;
        apply_args(&mut settings, args)?;
        normalize_panels(&mut settings)?;
        validate(&settings)?;

        Ok(LoadedConfig {
            settings,
            path,
            exists,
        })
    }
}

fn merge_file(settings: &mut Settings, file: FileConfig) -> Result<()> {
    if let Some(format) = file.format {
        settings.format = Some(
            Format::from_name(&format)
                .ok_or_else(|| AppError::runtime(format!("config: unknown format '{format}'")))?,
        );
    }
    if let Some(level) = file.level {
        settings.level = Level::from_name(&level)
            .ok_or_else(|| AppError::runtime(format!("config: unknown level '{level}'")))?;
    }
    if let Some(color) = file.color {
        settings.color = ColorChoice::from_name(&color)
            .ok_or_else(|| AppError::runtime(format!("config: unknown color mode '{color}'")))?;
    }
    if let Some(privacy) = file.privacy {
        settings.privacy = PrivacyMode::from_name(&privacy).ok_or_else(|| {
            AppError::runtime(format!("config: unknown privacy mode '{privacy}'"))
        })?;
    }
    if let Some(value) = file.refresh_seconds {
        settings.refresh_seconds = value;
    }
    if let Some(value) = file.cpu_sample_ms {
        settings.cpu_sample_ms = value;
    }
    if let Some(value) = file.device_limit {
        settings.device_limit = value;
    }
    if let Some(value) = file.lang {
        settings.language = Language::from_name(&value)
            .ok_or_else(|| AppError::runtime(format!("config: unknown language '{value}'")))?;
    }
    if let Some(value) = file.server.port {
        settings.server.port = value;
    }
    if let Some(value) = file.server.bind {
        settings.server.bind = parse_bind(&value, false)?;
    }
    if let Some(value) = file.server.allow_origin {
        settings.server.allow_origin = normalize_origin(&value)?;
    }
    if let Some(value) = file.server.cache_ttl_ms {
        settings.server.cache_ttl_ms = value;
    }
    if let Some(value) = file.server.rate_limit_per_min {
        settings.server.rate_limit_per_min = value;
    }
    if let Some(panels) = file.ui.panels {
        settings.ui.panels = panels;
    }
    if let Some(value) = file.ui.app_mode {
        settings.ui.app_mode = value;
    }
    if let Some(value) = file.ui.window_width {
        settings.ui.window_width = value;
    }
    if let Some(value) = file.ui.window_height {
        settings.ui.window_height = value;
    }
    Ok(())
}

fn apply_environment(settings: &mut Settings) -> Result<()> {
    if let Ok(value) = std::env::var("MI_FORMAT") {
        settings.format =
            Some(Format::from_name(&value).ok_or_else(|| {
                AppError::runtime(format!("MI_FORMAT: unknown format '{value}'"))
            })?);
    }
    if let Ok(value) = std::env::var("MI_LEVEL") {
        settings.level = Level::from_name(&value)
            .ok_or_else(|| AppError::runtime(format!("MI_LEVEL: unknown level '{value}'")))?;
    }
    if let Ok(value) = std::env::var("MI_COLOR") {
        settings.color = ColorChoice::from_name(&value)
            .ok_or_else(|| AppError::runtime(format!("MI_COLOR: unknown color mode '{value}'")))?;
    }
    if let Ok(value) = std::env::var("MI_PRIVACY") {
        settings.privacy = PrivacyMode::from_name(&value).ok_or_else(|| {
            AppError::runtime(format!("MI_PRIVACY: unknown privacy mode '{value}'"))
        })?;
    }
    if let Ok(value) = std::env::var("MI_LANG") {
        settings.language = Language::from_name(&value)
            .ok_or_else(|| AppError::runtime(format!("MI_LANG: unknown language '{value}'")))?;
    }
    if let Ok(value) = std::env::var("MI_REFRESH_SECONDS") {
        settings.refresh_seconds = parse_number(&value)?;
    }
    if let Ok(value) = std::env::var("MI_CPU_SAMPLE_MS") {
        settings.cpu_sample_ms = parse_number(&value)?;
    }
    if let Ok(value) = std::env::var("MI_DEVICE_LIMIT") {
        settings.device_limit = parse_number(&value)? as usize;
    }
    if let Ok(value) = std::env::var("MI_PORT") {
        settings.server.port = value
            .parse()
            .map_err(|_| AppError::runtime("MI_PORT must be a number"))?;
    }
    if let Ok(value) = std::env::var("MI_BIND") {
        settings.server.bind = parse_bind(&value, false)?;
    }
    if let Ok(value) = std::env::var("MI_ALLOW_ORIGIN") {
        settings.server.allow_origin = normalize_origin(&value)?;
    }
    if let Ok(value) = std::env::var("MI_CACHE_TTL_MS") {
        settings.server.cache_ttl_ms = parse_number(&value)?;
    }
    if let Ok(value) = std::env::var("MI_RATE_LIMIT") {
        settings.server.rate_limit_per_min = parse_number(&value)? as u32;
    }
    if let Ok(value) = std::env::var("MI_API_TOKEN") {
        let value = value.trim();
        if !value.is_empty() {
            settings.token = Some(value.to_string());
        }
    }
    Ok(())
}

fn apply_args(settings: &mut Settings, args: &Args) -> Result<()> {
    if args.format.is_some() {
        settings.format = args.format;
    }
    if args.level.is_some() {
        settings.level = args.level.unwrap_or_default();
    }
    if args.color.is_some() {
        settings.color = args.color.unwrap_or_default();
    }
    if args.privacy.is_some() {
        settings.privacy = args.privacy.unwrap_or_default();
    }
    if args.language.is_some() {
        settings.language = args.language.unwrap_or_default();
    }
    if let Some(value) = args.refresh {
        settings.refresh_seconds = value;
    }
    if let Some(value) = args.cpu_sample_ms {
        settings.cpu_sample_ms = value;
    }
    if let Some(value) = args.device_limit {
        settings.device_limit = value;
    }
    if let Some(value) = args.limit {
        settings.device_limit = value;
    }
    if let Some(value) = args.port {
        settings.server.port = value;
    }
    if let Some(value) = &args.bind {
        settings.server.bind = parse_bind(value, true)?;
    }
    if let Some(value) = &args.allow_origin {
        settings.server.allow_origin = normalize_origin(value)?;
    }
    if let Some(value) = args.cache_ttl_ms {
        settings.server.cache_ttl_ms = value;
    }
    if let Some(value) = args.rate_limit {
        settings.server.rate_limit_per_min = value;
    }
    if let Some(value) = &args.token {
        if !value.trim().is_empty() {
            settings.token = Some(value.trim().to_string());
        }
    }
    if !args.panels.is_empty() {
        settings.ui.panels = args.panels.clone();
    }
    if let Some(value) = args.app_mode {
        settings.ui.app_mode = value;
    }
    if let Some((width, height)) = args.window_size {
        settings.ui.window_width = width;
        settings.ui.window_height = height;
    }
    Ok(())
}

fn validate(settings: &Settings) -> Result<()> {
    if settings.refresh_seconds > 3_600 {
        return Err(AppError::usage("refresh interval must be 0-3600 seconds"));
    }
    if settings.cpu_sample_ms > 2_000 {
        return Err(AppError::usage("CPU sample interval must be 0-2000 ms"));
    }
    if settings.device_limit == 0 || settings.device_limit > 100_000 {
        return Err(AppError::usage("device limit must be between 1 and 100000"));
    }
    if settings.ui.window_width < 200 || settings.ui.window_width > 4_000 {
        return Err(AppError::usage("window width must be between 200 and 4000"));
    }
    if settings.ui.window_height < 200 || settings.ui.window_height > 4_000 {
        return Err(AppError::usage(
            "window height must be between 200 and 4000",
        ));
    }
    if settings.server.rate_limit_per_min == 0 {
        return Err(AppError::usage("rate limit must be greater than zero"));
    }
    if settings.server.cache_ttl_ms > 60_000 {
        return Err(AppError::usage("cache TTL must be 0-60000 ms"));
    }
    if let Some(origin) = &settings.server.allow_origin {
        if origin == "*" {
            return Err(AppError::usage(
                "--allow-origin cannot be '*'; list an explicit origin",
            ));
        }
        if !origin.starts_with("http://") && !origin.starts_with("https://") {
            return Err(AppError::usage(
                "--allow-origin must be an http:// or https:// origin",
            ));
        }
    }
    Ok(())
}

fn normalize_panels(settings: &mut Settings) -> Result<()> {
    for panel in &mut settings.ui.panels {
        let original = panel.clone();
        *panel = canonical_panel(&original)
            .ok_or_else(|| AppError::usage(format!("unknown UI panel '{original}'")))?
            .to_string();
    }
    Ok(())
}

fn canonical_panel(name: &str) -> Option<&'static str> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "overview" | "summary" | "all" => "overview",
        "system" | "sys" | "os" => "system",
        "cpu" | "processor" | "proc" => "cpu",
        "memory" | "mem" | "ram" => "memory",
        "gpu" | "graphics" | "video" => "gpu",
        "disk" | "disks" | "storage" => "disk",
        "network" | "net" | "nic" => "network",
        "display" | "displays" | "screen" | "monitor" => "display",
        "sensor" | "sensors" | "temp" | "thermal" => "sensor",
        "battery" | "bat" => "battery",
        "device" | "devices" | "dev" => "device",
        "driver" | "drivers" | "drv" => "driver",
        "problem" | "problems" | "prob" | "prb" | "issue" => "problem",
        "health" | "hlt" => "health",
        "app" | "apps" | "application" | "process" | "processes" | "window" | "windows" => "app",
        _ => return None,
    })
}

pub fn config_path(args: &Args) -> PathBuf {
    if let Some(path) = &args.config_path {
        return path.clone();
    }
    if let Ok(path) = std::env::var("MI_CONFIG") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    config_home().join("my-info").join("config.json")
}

fn config_home() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata);
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg);
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config");
    }
    PathBuf::from(".")
}

pub fn parse_bind(value: &str, cli: bool) -> Result<IpAddr> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("localhost") {
        return Ok(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
    }
    value.parse().map_err(|_| {
        let message = format!("invalid bind address '{value}' (use an IP such as 127.0.0.1)");
        if cli {
            AppError::usage(message)
        } else {
            AppError::runtime(message)
        }
    })
}

fn normalize_origin(value: &str) -> Result<Option<String>> {
    let value = value.trim().trim_end_matches('/');
    if value.is_empty() {
        return Ok(None);
    }
    if value == "*" {
        return Err(AppError::usage(
            "CORS origin '*' is not allowed; specify an explicit origin",
        ));
    }
    if !value.starts_with("http://") && !value.starts_with("https://") {
        return Err(AppError::usage(
            "CORS origin must start with http:// or https://",
        ));
    }
    if value.chars().any(|ch| ch.is_control() || ch == ' ') {
        return Err(AppError::usage("CORS origin contains invalid characters"));
    }
    if value
        .split_once("://")
        .is_some_and(|(_, rest)| rest.contains('/') || rest.contains('?'))
    {
        return Err(AppError::usage(
            "CORS origin must not contain a path or query",
        ));
    }
    Ok(Some(value.to_string()))
}

fn parse_number(value: &str) -> Result<u64> {
    value
        .trim()
        .parse()
        .map_err(|_| AppError::runtime(format!("invalid number '{value}'")))
}

/// Write a commented default configuration file.
pub fn init(path: &Path, force: bool) -> Result<()> {
    if path.exists() && !force {
        return Err(AppError::usage(format!(
            "{} already exists; use --force to overwrite",
            path.display()
        )));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = serde_json::to_string_pretty(&json!({
        "format": "text",
        "level": "normal",
        "color": "auto",
        "privacy": "standard",
        "lang": "auto",
        "refresh_seconds": 2,
        "cpu_sample_ms": 120,
        "device_limit": 100000,
        "server": {
            "port": 8787,
            "bind": "127.0.0.1",
            "allow_origin": null,
            "cache_ttl_ms": 1500,
            "rate_limit_per_min": 120
        },
        "ui": {
            "panels": [],
            "app_mode": true,
            "window_width": 520,
            "window_height": 820
        }
    }))? + "\n";
    std::fs::write(path, content)?;
    set_private_permissions(path)?;
    Ok(())
}

fn set_private_permissions(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

pub fn describe(loaded: &LoadedConfig) -> serde_json::Value {
    let settings = &loaded.settings;
    json!({
        "path": loaded.path.display().to_string(),
        "exists": loaded.exists,
        "format": settings.format.map(Format::name).unwrap_or("auto"),
        "level": settings.level.name(),
        "color": settings.color.name(),
        "privacy": settings.privacy.name(),
        "lang": settings.language.name(),
        "refresh_seconds": settings.refresh_seconds,
        "cpu_sample_ms": settings.cpu_sample_ms,
        "device_limit": settings.device_limit,
        "server": {
            "port": settings.server.port,
            "bind": settings.server.bind.to_string(),
            "token": if settings.token.is_some() { "<set>" } else { "<unset>" },
            "allow_origin": &settings.server.allow_origin,
            "cache_ttl_ms": settings.server.cache_ttl_ms,
            "rate_limit_per_min": settings.server.rate_limit_per_min,
        },
        "ui": {
            "panels": &settings.ui.panels,
            "app_mode": settings.ui.app_mode,
            "window_width": settings.ui.window_width,
            "window_height": settings.ui.window_height,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_panels() {
        assert_eq!(canonical_panel("disks"), Some("disk"));
        assert_eq!(canonical_panel("CPU"), Some("cpu"));
        assert_eq!(canonical_panel("overview"), Some("overview"));
        assert_eq!(canonical_panel("nope"), None);
    }
}

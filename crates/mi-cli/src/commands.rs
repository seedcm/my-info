//! 中文：命令分发、报告输出、导出与 watch。
//!
//! Command dispatch and report output.

use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::Instant;

use mi_core::render::{self, Format, RenderOptions};
use mi_core::{Engine, Language, Level, Privacy, Request, Sections, menu};

use crate::app::{AppError, Result};
use crate::args::{Args, ColorChoice, Command};
use crate::browser;
use crate::config::{self, LoadedConfig, Settings};
use crate::help;
use crate::server::{self, ServeOptions};

pub fn run(raw: Vec<String>) -> Result<u8> {
    let args = Args::parse(raw)?;

    if args.command == Command::Help {
        let text = help::text(args.topic.as_deref())?;
        write_stdout(&text)?;
        return Ok(0);
    }
    if args.help {
        let text = help::context(&args)?;
        write_stdout(&text)?;
        return Ok(0);
    }
    if args.version || args.command == Command::Version {
        write_stdout(&(help::version_text() + "\n"))?;
        return Ok(0);
    }
    if args.command == Command::License {
        write_stdout(include_str!("../../../LICENSE"))?;
        return Ok(0);
    }
    if args.command == Command::Config && args.init {
        let path = config::config_path(&args);
        config::init(&path, args.force)?;
        println!("Wrote {}", path.display());
        return Ok(0);
    }

    let loaded = Settings::load(&args)?;
    let settings = &loaded.settings;

    if args.reveal {
        eprintln!(
            "warning: identifiers (serials, MAC addresses, hostnames) are shown because --reveal was used"
        );
    }

    if args.watch && args.command != Command::Watch && args.command != Command::Export {
        return watch(&args, settings);
    }

    match args.command {
        Command::Index => show_index(&args, settings),
        Command::Config => show_config(&args, &loaded),
        Command::Caps => show_caps(&args, settings),
        Command::SelfTest => selftest(),
        Command::Explain => explain(&args),
        Command::Serve => serve(&args, settings, false),
        Command::Ui => serve(&args, settings, true),
        Command::Watch => watch(&args, settings),
        Command::Export => export(&args, settings),
        Command::Summary
        | Command::All
        | Command::System
        | Command::Cpu
        | Command::Memory
        | Command::Gpu
        | Command::Disk
        | Command::Network
        | Command::Display
        | Command::Sensor
        | Command::Battery
        | Command::Device
        | Command::Driver
        | Command::Problem
        | Command::Health
        | Command::App
        | Command::Monitor => show_report(&args, settings),
        Command::Version | Command::Help | Command::License => Ok(0),
    }
}

fn show_index(args: &Args, settings: &Settings) -> Result<u8> {
    if args.menu_code.is_some() {
        return show_report(args, settings);
    }
    let format = resolve_format(args, settings)?;
    let text = if format == Format::Json {
        menu_json(args.compact)?
    } else {
        menu_text(args.quiet)
    };
    if let Some(path) = &args.output {
        write_file(path, &text, args.quiet)?;
    } else {
        write_stdout(&text)?;
    }
    Ok(0)
}

fn menu_text(quiet: bool) -> String {
    let mut output = String::new();
    if !quiet {
        output.push_str(&format!(
            "my-info {}\n编号与英文参数 / numbered and English selectors\n\n",
            env!("CARGO_PKG_VERSION")
        ));
        output.push_str(
            "用法 / Usage:\n  mi <编号|英文> [选项]      例：mi 01   mi system   mi 0101   mi hostname\n  mi 20 / mi all            全部信息 / complete report\n  mi summary                简短概览 / short overview\n  mi --help                 完整帮助 / full help\n\n",
        );
    }
    for node in menu::NODES {
        if node.level == 1 {
            output.push_str(&format!("{:<2}  {} / {}\n", node.code, node.zh, node.en));
        } else {
            output.push_str(&format!(
                "    {:<4}  {} / {}\n",
                node.code, node.zh, node.en
            ));
        }
    }
    output
}

fn menu_json(compact: bool) -> Result<String> {
    let nodes: Vec<serde_json::Value> = menu::NODES
        .iter()
        .map(|node| {
            serde_json::json!({
                "code": node.code,
                "level": node.level,
                "section": node.section.name(),
                "zh": node.zh,
                "en": node.en,
                "fields": node.fields,
                "tables": node.tables,
                "columns": node.columns,
                "rows": node.rows,
            })
        })
        .collect();
    let value = serde_json::json!({
        "schema": "mi.menu/v1",
        "version": env!("CARGO_PKG_VERSION"),
        "nodes": nodes,
    });
    if compact {
        Ok(serde_json::to_string(&value)?)
    } else {
        Ok(serde_json::to_string_pretty(&value)?)
    }
}

fn show_report(args: &Args, settings: &Settings) -> Result<u8> {
    let format = resolve_format(args, settings)?;
    let options = render_options(args, settings, format);
    let request = build_request(args, settings);
    let started = Instant::now();
    let report = Engine::collect(&request);
    if args.verbose {
        eprintln!(
            "mi: collected {} section(s) in {} ms",
            report.sections.len(),
            started.elapsed().as_millis()
        );
    }
    let rendered = render::render(&report, format, &options)?;
    if let Some(path) = &args.output {
        write_file(path, &rendered, args.quiet)?;
    } else {
        write_stdout(&rendered)?;
    }
    Ok(0)
}

fn export(args: &Args, settings: &Settings) -> Result<u8> {
    if args.output.is_none() {
        return show_report(args, settings);
    }
    let format = resolve_format(args, settings)?;
    let options = render_options(args, settings, format);
    let request = build_request(args, settings);
    let started = Instant::now();
    let report = Engine::collect(&request);
    if args.verbose {
        eprintln!(
            "mi: collected {} section(s) in {} ms",
            report.sections.len(),
            started.elapsed().as_millis()
        );
    }
    let rendered = render::render(&report, format, &options)?;
    write_file(
        args.output.as_deref().unwrap_or(Path::new("-")),
        &rendered,
        args.quiet,
    )?;
    Ok(0)
}

fn explain(args: &Args) -> Result<u8> {
    let topic = args.topic.as_deref().unwrap_or("");
    let text = help::explain(topic)?;
    write_stdout(&text)?;
    Ok(0)
}

fn watch(args: &Args, settings: &Settings) -> Result<u8> {
    if !std::io::stdout().is_terminal() {
        return Err(AppError::usage(
            "watch mode requires an interactive terminal",
        ));
    }
    let format = resolve_format(args, settings)?;
    if !matches!(format, Format::Text | Format::Plain) {
        return Err(AppError::usage(
            "watch mode supports text or plain output only",
        ));
    }
    let options = render_options(args, settings, format);
    let request = build_request(args, settings);
    loop {
        let started = Instant::now();
        let report = Engine::collect(&request);
        let rendered = render::render(&report, format, &options)?;
        let clear = "\x1b[2J\x1b[H";
        let lock = if args.lock {
            "🔒 LOCKED / 已锁定 · "
        } else {
            ""
        };
        let footer = format!(
            "{lock}Refreshing every {}s · collected in {} ms · Ctrl+C to stop",
            settings.refresh_seconds.max(1),
            started.elapsed().as_millis()
        );
        let text = format!("{clear}{rendered}\n{footer}");
        write_stdout(&text)?;
        std::thread::sleep(std::time::Duration::from_secs(
            settings.refresh_seconds.max(1),
        ));
    }
}

fn serve(args: &Args, settings: &Settings, ui: bool) -> Result<u8> {
    let options = ServeOptions {
        bind: settings.server.bind,
        port: settings.server.port,
        token: settings.token.clone(),
        allow_origin: settings.server.allow_origin.clone(),
        privacy: settings.privacy,
        reveal: args.reveal,
        cache_ttl_ms: settings.server.cache_ttl_ms,
        rate_limit_per_min: settings.server.rate_limit_per_min,
        cpu_sample_ms: settings.cpu_sample_ms,
        device_limit: settings.device_limit,
        targets: args.targets.clone(),
        quiet: args.quiet,
        verbose: args.verbose,
    };
    let open = args.open.unwrap_or(ui);
    let mut panels = settings.ui.panels.clone();
    if ui && panels.is_empty() && !args.targets.is_empty() {
        panels.push("app".to_string());
    }
    let custom_title = args.title.clone();
    let app_mode = settings.ui.app_mode;
    let width = settings.ui.window_width;
    let height = settings.ui.window_height;
    let refresh = settings.refresh_seconds;
    let quiet = args.quiet;
    let ui_lang = match args.language.unwrap_or(settings.language) {
        Language::En => Some("en"),
        Language::Zh => Some("zh"),
        Language::Both => Some("both"),
        Language::Auto => None,
    };
    let result = server::run(options, |ready| {
        if quiet && !open {
            let url = with_language(&ready.url, ui_lang);
            if ready.generated_token {
                println!("{}", with_token(&url, ready.token.as_deref()));
            } else {
                println!("{url}");
            }
        }
        if !open {
            return;
        }
        if !ui {
            let base = with_language(&ready.url, ui_lang);
            let url = with_token(&base, ready.token.as_deref());
            if !browser::open(&url, false, width, height) {
                eprintln!("Open this URL in a browser: {url}");
            }
            return;
        }
        if panels.is_empty() {
            let mut url = format!("{}?refresh={refresh}", ready.url);
            if let Some(title) = &custom_title {
                url.push_str("&title=");
                url.push_str(&percent_encode(title));
            }
            if let Some(lang) = ui_lang {
                url.push_str("&lang=");
                url.push_str(lang);
            }
            let url = with_token(&url, ready.token.as_deref());
            if !browser::open(&url, app_mode, width, height) {
                eprintln!("Open this URL in a browser: {url}");
            }
            return;
        }
        for panel in &panels {
            let title = custom_title
                .clone()
                .unwrap_or_else(|| format!("my-info · {}", title_case(panel)));
            let url = panel_url(
                &ready.url,
                panel,
                refresh,
                &title,
                ui_lang,
                ready.token.as_deref(),
            );
            if !browser::open(&url, app_mode, width, height) {
                eprintln!("Open this URL in a browser: {url}");
            }
        }
    });
    result.map(|()| 0)
}

fn show_config(args: &Args, loaded: &LoadedConfig) -> Result<u8> {
    let description = config::describe(loaded);
    let json = serde_json::to_string_pretty(&description)?;
    if args.format == Some(Format::Json) {
        write_stdout(&(json + "\n"))?;
    } else {
        let mut text = String::new();
        text.push_str(&format!(
            "Configuration: {} ({})\n\n",
            loaded.path.display(),
            if loaded.exists {
                "present"
            } else {
                "not created; defaults in use"
            }
        ));
        text.push_str(&json);
        text.push('\n');
        write_stdout(&text)?;
    }
    Ok(0)
}

fn show_caps(args: &Args, _settings: &Settings) -> Result<u8> {
    let platform = mi_core::collectors::platform_info();
    let mut sections: Vec<String> = mi_core::collectors::registry()
        .iter()
        .flat_map(|collector| collector.sections().iter())
        .map(|section| section.name().to_string())
        .collect();
    sections.sort();
    sections.dedup();
    let value = serde_json::json!({
        "platform": platform,
        "sections": sections,
        "features": platform.capabilities,
    });
    if args.format == Some(Format::Json) {
        write_stdout(&(serde_json::to_string_pretty(&value)? + "\n"))?;
    } else {
        let mut text = String::new();
        text.push_str(&format!(
            "Platform: {} {} ({})\n",
            platform.family, platform.arch, platform.backend
        ));
        text.push_str(&format!("Sections: {}\n", sections.join(", ")));
        text.push_str(&format!("Features: {}\n", platform.capabilities.join(", ")));
        write_stdout(&text)?;
    }
    Ok(0)
}

fn selftest() -> Result<u8> {
    let mut failures = 0;
    let privacy = Privacy::standard();
    println!("my-info {} self-test", env!("CARGO_PKG_VERSION"));

    let request = Request {
        sections: Sections::SYSTEM | Sections::CPU | Sections::MEMORY,
        level: Level::Detail,
        privacy,
        cpu_sample_ms: 0,
        device_limit: 100,
        targets: mi_core::Targets::default(),
        items: Vec::new(),
        monitor: false,
        root: None,
    };
    let report = Engine::collect(&request);
    let json = serde_json::to_string(&report)?;
    match serde_json::from_str::<mi_core::Report>(&json) {
        Ok(decoded) if decoded.schema == mi_core::model::SCHEMA_ID => {
            println!("  ok    report schema round-trip");
        }
        _ => {
            println!("  FAIL  report schema round-trip");
            failures += 1;
        }
    }

    let serial = privacy.serial("SERIAL-EXAMPLE");
    let hostname = privacy.hostname("workstation");
    if serial == "<redacted>" && !hostname.eq_ignore_ascii_case("workstation") {
        println!("  ok    privacy redaction");
    } else {
        println!("  FAIL  privacy redaction");
        failures += 1;
    }

    let registry = mi_core::collectors::registry();
    if !registry.is_empty() && !report.platform.arch.is_empty() {
        println!("  ok    collectors and platform backend");
    } else {
        println!("  FAIL  collectors and platform backend");
        failures += 1;
    }

    if failures == 0 {
        println!("All checks passed.");
        Ok(0)
    } else {
        println!("{failures} check(s) failed.");
        Ok(1)
    }
}

fn build_request(args: &Args, settings: &Settings) -> Request {
    Request {
        sections: args.sections,
        level: settings.level,
        privacy: Privacy {
            mode: settings.privacy,
            reveal: args.reveal,
        },
        cpu_sample_ms: settings.cpu_sample_ms,
        device_limit: settings.device_limit,
        targets: args.targets.clone(),
        items: args.items.clone(),
        monitor: args.command == Command::Monitor,
        root: None,
    }
}

fn resolve_format(args: &Args, settings: &Settings) -> Result<Format> {
    if let Some(format) = args.format {
        return Ok(format);
    }
    if let Some(path) = &args.output {
        if let Some(format) = format_from_path(path) {
            return Ok(format);
        }
    }
    Ok(settings.format.unwrap_or(Format::Text))
}

fn format_from_path(path: &Path) -> Option<Format> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match extension.as_str() {
        "json" => Format::Json,
        "csv" => Format::Csv,
        "md" | "markdown" => Format::Markdown,
        "html" | "htm" => Format::Html,
        "txt" | "text" => Format::Text,
        _ => return None,
    })
}

fn render_options(args: &Args, settings: &Settings, format: Format) -> RenderOptions {
    RenderOptions {
        color: color_enabled(settings.color, format, args.output.as_deref()),
        width: terminal_width(),
        filter: args.filter.clone(),
        quiet: args.quiet,
        compact: args.compact,
        level: settings.level,
        items: args.items.clone(),
        language: settings.language,
        lock: args.lock,
        menu: args.menu_code.as_deref().and_then(menu::find_code),
        monitor: args.command == Command::Monitor,
    }
}

fn color_enabled(choice: ColorChoice, format: Format, output: Option<&Path>) -> bool {
    if !matches!(format, Format::Text | Format::Plain) || output.is_some() {
        return false;
    }
    match choice {
        ColorChoice::Always => true,
        ColorChoice::Never => false,
        ColorChoice::Auto => {
            std::io::stdout().is_terminal()
                && std::env::var_os("NO_COLOR").is_none()
                && std::env::var("TERM")
                    .map(|term| term != "dumb")
                    .unwrap_or(true)
        }
    }
}

fn terminal_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(120)
        .clamp(40, 240)
}

fn write_file(path: &Path, content: &str, quiet: bool) -> Result<()> {
    if path == Path::new("-") {
        write_stdout(content)?;
        return Ok(());
    }
    if path.is_dir() {
        return Err(AppError::runtime(format!(
            "{} is a directory",
            path.display()
        )));
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .map_err(|error| AppError::runtime(format!("cannot write {}: {error}", path.display())))?;
    file.write_all(content.as_bytes())
        .map_err(|error| AppError::runtime(format!("cannot write {}: {error}", path.display())))?;
    file.flush()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    if !quiet {
        eprintln!("Wrote {} ({} bytes)", path.display(), content.len());
    }
    Ok(())
}

fn write_stdout(content: &str) -> Result<()> {
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(content.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(AppError::from(error)),
    }
}

fn with_token(url: &str, token: Option<&str>) -> String {
    match token {
        Some(token) if !token.is_empty() => format!("{url}#token={}", percent_encode(token)),
        _ => url.to_string(),
    }
}

fn panel_url(
    base: &str,
    panel: &str,
    refresh: u64,
    title: &str,
    language: Option<&str>,
    token: Option<&str>,
) -> String {
    let mut url = format!(
        "{}?panel={}&mode=window&refresh={}&title={}",
        base,
        percent_encode(panel),
        refresh,
        percent_encode(title)
    );
    if let Some(language) = language {
        url.push_str("&lang=");
        url.push_str(language);
    }
    if let Some(token) = token.filter(|token| !token.is_empty()) {
        url.push_str("#token=");
        url.push_str(&percent_encode(token));
    }
    url
}

fn with_language(url: &str, language: Option<&str>) -> String {
    match language {
        Some(language) => format!(
            "{url}{}lang={language}",
            if url.contains('?') { '&' } else { '?' }
        ),
        None => url.to_string(),
    }
}

fn percent_encode(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                output.push(byte as char);
            }
            _ => output.push_str(&format!("%{byte:02X}")),
        }
    }
    output
}

fn title_case(value: &str) -> String {
    match value {
        "cpu" => "CPU".to_string(),
        "gpu" => "GPU".to_string(),
        "disk" => "Disks".to_string(),
        "display" => "Displays".to_string(),
        "sensor" => "Sensors".to_string(),
        "device" => "Devices".to_string(),
        "driver" => "Drivers".to_string(),
        "app" => "Applications".to_string(),
        "problem" => "Problems".to_string(),
        _ => {
            let mut chars = value.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_fragments() {
        assert_eq!(percent_encode("abc-123"), "abc-123");
        assert_eq!(percent_encode("a b&c"), "a%20b%26c");
    }

    #[test]
    fn builds_panel_urls() {
        let url = panel_url(
            "http://127.0.0.1:8787/",
            "cpu",
            2,
            "my-info · CPU",
            Some("both"),
            Some("secret"),
        );
        assert!(url.contains("panel=cpu"));
        assert!(url.contains("mode=window"));
        assert!(url.ends_with("#token=secret"));
    }

    #[test]
    fn infers_formats() {
        assert_eq!(
            format_from_path(Path::new("report.json")),
            Some(Format::Json)
        );
        assert_eq!(
            format_from_path(Path::new("report.md")),
            Some(Format::Markdown)
        );
        assert_eq!(format_from_path(Path::new("report")), None);
    }
}

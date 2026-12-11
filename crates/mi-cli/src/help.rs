//! Help and version text.

use crate::app::{AppError, Result};
use crate::args::Command;

pub fn version_text() -> String {
    format!(
        "my-info {version}\nreport schema: {schema}\nplatform: {os} {arch}",
        version = env!("CARGO_PKG_VERSION"),
        schema = mi_core::model::SCHEMA_ID,
        os = std::env::consts::OS,
        arch = std::env::consts::ARCH,
    )
}

pub fn text(topic: Option<&str>) -> Result<String> {
    match topic {
        None => Ok(general()),
        Some(topic) => {
            let command = Command::from_name(topic)
                .ok_or_else(|| AppError::usage(format!("unknown help topic '{topic}'")))?;
            Ok(command_help(command))
        }
    }
}

fn general() -> String {
    let mut output = String::new();
    output.push_str(&format!(
        "my-info {} — cross-platform system and hardware information\n\n",
        env!("CARGO_PKG_VERSION")
    ));
    output.push_str("Usage:\n");
    output.push_str("  mi [COMMAND] [MAIN...] [secondary...] [-flags...]\n\n");
    output.push_str("Commands (full name or abbreviation):\n");
    for (names, description) in [
        ("summary, sum", Command::Summary.description()),
        ("all, everything", Command::All.description()),
        ("system, sys, os", Command::System.description()),
        ("cpu, proc", Command::Cpu.description()),
        ("memory, mem, ram", Command::Memory.description()),
        ("gpu, graphics", Command::Gpu.description()),
        ("disk, storage, drive", Command::Disk.description()),
        ("network, net, nic", Command::Network.description()),
        ("display, screen, monitor", Command::Display.description()),
        ("sensor, temp, thermal", Command::Sensor.description()),
        ("battery, bat", Command::Battery.description()),
        ("device, dev, hw", Command::Device.description()),
        ("driver, drv", Command::Driver.description()),
        ("problem, prob, issue", Command::Problem.description()),
        ("health, hlt", Command::Health.description()),
        ("serve, srv", Command::Serve.description()),
        ("ui, win", Command::Ui.description()),
        ("watch, mon", Command::Watch.description()),
        ("export, exp", Command::Export.description()),
        ("caps, features", Command::Caps.description()),
        ("config, cfg", Command::Config.description()),
        ("version, ver", Command::Version.description()),
        ("help, h, ?", Command::Help.description()),
        ("selftest, test", Command::SelfTest.description()),
        ("license, lic", Command::License.description()),
    ] {
        output.push_str(&format!("  {names:<26} {description}\n"));
    }

    output.push_str("\nMAIN parameters — information domains (uppercase, combine freely):\n");
    for (letter, name, description) in [
        ('A', "all", "every section"),
        ('S', "system", "OS, firmware, board"),
        ('C', "cpu", "processor"),
        ('M', "memory", "RAM and swap"),
        ('G', "gpu", "graphics"),
        ('D', "disk", "block devices and filesystems"),
        ('N', "network", "interfaces and addresses"),
        ('V', "display", "monitors and connectors"),
        ('T', "sensor", "temperatures, fans, power"),
        ('B', "battery", "AC and batteries"),
        ('E', "device", "PCI/USB/platform inventory"),
        ('R', "driver", "modules and bound drivers"),
        ('P', "problem", "unbound, unknown or faulty hardware"),
        ('H', "health", "aggregated checks"),
    ] {
        output.push_str(&format!("  {letter}  {name:<9} {description}\n"));
    }

    output.push_str(
        "\nDomain names also work after a command, e.g. mi watch disk or mi export cpu.\n",
    );
    output.push_str("\nsecondary parameters — output and behaviour (lowercase, combine freely):\n");
    for (letters, description) in [
        (
            "j c m h t p",
            "format: JSON, CSV, Markdown, HTML, text, plain",
        ),
        ("b d a", "detail: brief, detail, all"),
        ("n q v w", "no colour, quiet, verbose, watch"),
        (
            "s r",
            "strict privacy, reveal identifiers (explicit opt-in)",
        ),
    ] {
        output.push_str(&format!("  {letters:<14} {description}\n"));
    }

    output.push_str("\nOptions:\n");
    for (option, description) in [
        ("-h, --help", "show help (also after a command)"),
        ("-V, --version", "show version"),
        ("-j, --json", "JSON output"),
        ("-c, --csv", "CSV output"),
        ("-m, --markdown", "Markdown output"),
        ("--html", "HTML output"),
        (
            "--format <name>",
            "text, plain, json, csv, markdown or html",
        ),
        ("--level <name>", "brief, normal, detail or all"),
        ("--sections <list>", "select domains by name or letter"),
        ("--privacy <mode>", "standard or strict"),
        ("--color <mode>", "auto, always or never"),
        ("--device-limit <n>", "maximum inventory devices (1-5000)"),
        (
            "--cpu-sample-ms <n>",
            "CPU utilisation sample window (0-2000)",
        ),
        ("--cache-ttl <ms>", "server report cache TTL (0-60000)"),
        ("--rate-limit <n>", "server requests/minute/IP"),
        ("-b, --bind <ip>", "server bind address (default 127.0.0.1)"),
        (
            "-p, --port <port>",
            "server port (default 8787; 0 = any free port)",
        ),
        (
            "-t, --token <token>",
            "API token (required for non-loopback binds)",
        ),
        ("--allow-origin <origin>", "explicit CORS origin"),
        (
            "-i, --refresh <seconds>",
            "watch/UI refresh interval (0 disables UI auto refresh)",
        ),
        ("-f, --filter <text>", "filter device/driver/problem rows"),
        ("-L, --limit <n>", "maximum inventory rows"),
        ("-o, --output <path>", "write the report to a file"),
        ("--panel <name>", "UI panel to open (repeatable)"),
        ("--window-size <WxH>", "dashboard window size"),
        ("--title <text>", "window title hint"),
        (
            "--app / --no-app",
            "use a browser app window when available",
        ),
        ("--open / --no-open", "open a browser for serve/ui"),
        ("--init", "write a default configuration file"),
        ("--force", "overwrite an existing configuration"),
        ("--config <path>", "alternate configuration file"),
        ("--no-config", "ignore the configuration file"),
        ("--compact", "compact JSON"),
        ("--strict", "hide IP addresses and MAC details"),
        ("--reveal", "show serial numbers and identifiers"),
        ("-n, --no-color", "disable ANSI colour"),
        ("-q, --quiet", "suppress headings and notes"),
        ("-v, --verbose", "verbose diagnostics"),
        ("-w, --watch", "refresh in the terminal"),
    ] {
        output.push_str(&format!("  {option:<28} {description}\n"));
    }

    output.push_str("\nExamples:\n");
    output.push_str("  mi                          # short overview of everything\n");
    output.push_str("  mi system                   # operating system and firmware\n");
    output.push_str("  mi cpu dn                   # CPU details, no colour\n");
    output.push_str("  mi all A -j                 # complete JSON report\n");
    output.push_str("  mi device -f usb            # only USB-related device rows\n");
    output.push_str("  mi problem -j               # machine-readable problem list\n");
    output.push_str("  mi watch disk -i 2          # live disk usage in the terminal\n");
    output.push_str("  mi serve -p 8787            # JSON API + dashboard\n");
    output.push_str("  mi ui --panel cpu --panel device  # two dashboard windows\n");
    output.push_str("  mi export -o report.json    # infer JSON from the extension\n\n");
    output.push_str(
        "Privacy: serial numbers, UUIDs, hostnames and MAC vendor tails are masked by default.\n",
    );
    output.push_str("The tool never makes network requests and never sends data anywhere.\n");
    output
}

fn command_help(command: Command) -> String {
    let mut output = String::new();
    if command == Command::Help {
        output.push_str("Usage: mi help [COMMAND]\n\nShow general help or help for one command, for example: mi help cpu.\n");
        return output;
    }
    if command == Command::Version {
        output.push_str(
            "Usage: mi version\n\nShow the my-info version, report schema and platform.\n",
        );
        return output;
    }
    if command == Command::License {
        output.push_str("Usage: mi license\n\nShow the MIT license.\n");
        return output;
    }
    if command == Command::Caps {
        output.push_str("Usage: mi caps\n\nShow the sections, backend and features available on this platform.\n");
        return output;
    }
    if command == Command::Config {
        output.push_str("Usage: mi config [--init] [--force] [--config PATH]\n\nShow the resolved configuration and its path. --init writes a default file (mode 0600) without any token.\n");
        return output;
    }
    if command == Command::SelfTest {
        output.push_str("Usage: mi selftest\n\nRun quick internal checks for the data model, privacy masks and collector availability.\n");
        return output;
    }
    if command == Command::Serve {
        output.push_str("Usage: mi serve [MAIN...] [options]\n\nRun the JSON API and dashboard on http://127.0.0.1:8787/ by default.\nNon-loopback binds require a token; if omitted, a random token is generated and printed once.\n\nExamples:\n  mi serve\n  mi serve -p 9000 --open\n  mi serve -b 0.0.0.0 --allow-origin https://example.com\n");
        return output;
    }
    if command == Command::Ui {
        output.push_str("Usage: mi ui [MAIN...] [options]\n\nStart the local server and open one or more dashboard windows.\nUse --panel NAME (repeatable) to pin windows to sections such as cpu, disk or device.\n\nExamples:\n  mi ui\n  mi ui --panel cpu --panel device\n  mi ui --panel problem --window-size 600x900 --no-app\n");
        return output;
    }
    if command == Command::Watch {
        output.push_str("Usage: mi watch [MAIN...] [-i SECONDS]\n\nRefresh a terminal view.\n\nExamples:\n  mi watch cpu\n  mi watch -i 1\n");
        return output;
    }
    if command == Command::Export {
        output.push_str("Usage: mi export [MAIN...] [-o PATH] [--format NAME]\n\nWrite a report to a file. The format is inferred from the extension when possible.\n");
        return output;
    }

    output.push_str(&format!(
        "Usage: mi {name} [MAIN...] [secondary...] [-flags...]\n\n{description}\n",
        name = command.name(),
        description = command.description()
    ));
    if command == Command::Summary {
        output.push_str("\nDefault when no command is given: a brief overview. Use mi all for the full normal-detail report.\n");
    }
    if command.is_data() {
        output.push_str(&format!(
            "\nDefault sections: {}\n",
            command.default_sections().letters()
        ));
    }
    output.push_str("\nExamples:\n");
    match command {
        Command::Cpu => output.push_str("  mi cpu\n  mi cpu d\n  mi cpu j\n  mi cpu -f amd\n"),
        Command::Device => output.push_str(
            "  mi device\n  mi device a\n  mi device -f usb\n  mi device --filter network\n",
        ),
        Command::Problem => {
            output.push_str("  mi problem\n  mi problem j\n  mi problem -f thermal\n")
        }
        Command::All => output.push_str("  mi all\n  mi all A -j\n  mi all SCM\n"),
        Command::Summary => output.push_str("  mi\n  mi -j\n"),
        _ => output.push_str(&format!(
            "  mi {}\n  mi {} -j\n",
            command.name(),
            command.name()
        )),
    }
    output.push_str("\nUse mi help for the complete command and parameter reference.\n");
    output
}

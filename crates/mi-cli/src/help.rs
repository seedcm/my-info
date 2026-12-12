//! Help, combination help and problem explanations.
//!
//! Every command/option has a Chinese and an English line.  `mi help COMMAND`
//! shows the command's sub-items; `mi COMMAND ... --help` or a trailing `?`
//! shows the resolved combination.

use mi_core::diagnostics;
use mi_core::items;
use mi_core::menu;
use mi_core::{Engine, Level, Privacy, Request, Sections};

use crate::app::{AppError, Result};
use crate::args::{Args, Command};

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
    let Some(topic) = topic else {
        return Ok(general());
    };
    let mut parts = topic.split_whitespace();
    let Some(first) = parts.next() else {
        return Ok(general());
    };
    if let Some(command) = Command::from_name(first) {
        let mut output = command_help(command);
        let rest: Vec<&str> = parts.collect();
        if !rest.is_empty() {
            let query = rest.join(" ");
            if diagnostics::guide(&query).is_some() {
                output.push_str(&explain(&query)?);
            } else {
                output.push_str(&item_help_for(&query, command.default_sections())?);
            }
        }
        return Ok(output);
    }
    explain(topic)
}

/// Help for the actual command/sections/items/flags after parsing.
pub fn context(args: &Args) -> Result<String> {
    if args.command == Command::Help {
        return text(args.topic.as_deref());
    }
    if args.command == Command::Explain {
        return explain(args.topic.as_deref().unwrap_or(""));
    }
    if let Some(code) = args.menu_code.as_deref() {
        return menu::resolve(code).map(menu_help).map_err(AppError::usage);
    }
    if !args.explicit_command
        && args.items.is_empty()
        && args.targets.is_empty()
        && args.topic.is_none()
        && !args.lock
    {
        return Ok(general());
    }
    let mut output = command_help(args.command);
    output.push_str(&combination(args));
    Ok(output)
}

/// Explain a problem code, command or sub-item.
pub fn explain(topic: &str) -> Result<String> {
    let topic = topic.trim();
    if topic.is_empty() {
        return Ok("Usage: mi explain <problem-code|command|item>\n\
用法：mi explain <问题代码|命令|子项>\n\n\
Examples / 示例:\n  mi explain pci.no_driver\n  mi explain cpu.usage\n  mi explain problem\n"
            .to_string());
    }
    if let Some(command) = Command::from_name(topic) {
        return Ok(command_help(command));
    }
    if let Some(guide) = diagnostics::guide(topic) {
        return Ok(problem_explanation(guide.code, guide));
    }
    if let Ok(item) = items::resolve(topic, Sections::ALL) {
        return Ok(item_explanation(item));
    }
    if let Ok(node) = menu::resolve(topic) {
        return Ok(menu_help(node));
    }
    if topic.contains('.') {
        return Ok(problem_explanation(
            topic,
            diagnostics::guide(topic).unwrap_or(&diagnostics::ProblemGuide {
                code: "generic",
                title_zh: "未登记的问题代码",
                title_en: "Unregistered problem code",
                advice_zh: "先运行 mi problem -d 查看实例；再用 mi help problem 了解命令。",
                advice_en: "Run mi problem -d to inspect the instance, then see mi help problem.",
                commands: &["mi problem -d", "mi problem -f <code> -d"],
            }),
        ));
    }
    Err(AppError::usage(format!(
        "unknown explain topic '{topic}' (try a problem code, command or item)"
    )))
}

fn problem_explanation(code: &str, guide: &diagnostics::ProblemGuide) -> String {
    let mut output = String::new();
    output.push_str(&format!(
        "Problem / 问题: {code}\n  {} / {}\n\n",
        guide.title_zh, guide.title_en
    ));
    output.push_str(&format!(
        "Why / 原因:\n  {} / {}\n\n",
        guide.advice_zh, guide.advice_en
    ));
    output.push_str("Inspect / 排查命令:\n");
    for command in diagnostics::inspect_commands(code, None) {
        output.push_str(&format!("  {command}\n"));
    }
    output.push_str(
        "\nShow the live instance / 查看当前实例:\n  mi problem -f <code> -d\n  mi problem -j\n",
    );

    let request = Request::new(Sections::PROBLEM)
        .with_level(Level::Normal)
        .with_privacy(Privacy::standard());
    let report = Engine::collect(&request);
    let matching: Vec<_> = report
        .problems
        .iter()
        .filter(|problem| problem.code == code || problem.code.starts_with(&format!("{code}.")))
        .collect();
    if !matching.is_empty() {
        output.push_str("\nDetected now / 当前检测到:\n");
        for problem in matching.iter().take(10) {
            output.push_str(&format!(
                "  [{}] {} — {}{}\n",
                problem.severity,
                problem.code,
                problem.title,
                problem
                    .device
                    .as_deref()
                    .map(|device| format!(" ({device})"))
                    .unwrap_or_default()
            ));
        }
    }
    output
}

fn item_explanation(item: &items::ItemSpec) -> String {
    format!(
        "Item / 子项: {}\n  {} / {}\n  Section / 信息域: {} ({})\n\n\
Use / 用法:\n  mi {} --item {}\n  mi {} {} -d\n  mi help {}\n",
        items::qualified(item),
        item.zh,
        item.en,
        item.section.name(),
        item.section.letters(),
        item.section.name(),
        items::qualified(item),
        item.section.name(),
        item.key,
        item.section.name()
    )
}

fn item_help_for(query: &str, sections: Sections) -> Result<String> {
    let item = items::resolve(query, sections).map_err(|message| {
        AppError::usage(format!("{message}; try mi help {}", sections.name()))
    })?;
    Ok(item_explanation(item))
}

fn combination(args: &Args) -> String {
    let mut output = String::new();
    output.push_str("\nResolved combination / 解析后的组合:\n");
    output.push_str(&format!(
        "  command / 命令: {} ({})\n",
        args.command.name(),
        args.command.description_zh()
    ));
    if let Some(code) = args.menu_code.as_deref() {
        if let Ok(node) = menu::resolve(code) {
            output.push_str(&format!(
                "  menu / 编号: {}  {} / {}\n",
                node.code, node.zh, node.en
            ));
        }
    }
    output.push_str(&format!(
        "  sections / 信息域: {}{}\n",
        args.sections.letters(),
        if args.sections.names().is_empty() {
            " (none)".to_string()
        } else {
            format!(" ({})", args.sections.names().join(", "))
        }
    ));
    if !args.items.is_empty() {
        output.push_str(&format!("  items / 子项: {}\n", args.items.join(", ")));
        for item in &args.items {
            if let Some(spec) = items::ITEMS
                .iter()
                .find(|spec| items::qualified(spec) == *item)
            {
                output.push_str(&format!("    {} — {} / {}\n", item, spec.zh, spec.en));
            }
        }
    }
    if !args.targets.is_empty() {
        output.push_str("  targets / 目标:");
        if !args.targets.pids.is_empty() {
            output.push_str(&format!(
                " pid={}",
                args.targets
                    .pids
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        if !args.targets.processes.is_empty() {
            output.push_str(&format!(" process={}", args.targets.processes.join(",")));
        }
        if !args.targets.windows.is_empty() {
            output.push_str(&format!(" window={}", args.targets.windows.join(",")));
        }
        if !args.targets.applications.is_empty() {
            output.push_str(&format!(
                " application={}",
                args.targets.applications.join(",")
            ));
        }
        if !args.targets.queries.is_empty() {
            output.push_str(&format!(" target={}", args.targets.queries.join(",")));
        }
        if args.targets.children != mi_core::ChildPolicy::None {
            output.push_str(&format!(" children={}", args.targets.children.label()));
        }
        output.push('\n');
    }
    if args.lock {
        output.push_str(&format!(
            "  lock / 锁定: on, refresh {}s\n",
            args.refresh.unwrap_or(2)
        ));
    }
    if let Some(language) = args.language {
        output.push_str(&format!("  language / 语言: {}\n", language.name()));
    }
    output.push_str("\nComposable examples / 组合示例:\n");
    for example in [
        "  mi app --process firefox cpu -lock2",
        "  mi app --window YouTube --item app.window -lock1",
        "  mi app --pid 123 --lang both -j",
        "  mi display fps -lock2",
        "  mi cpu usage --item cpu.cache --lang zh",
        "  mi problem warning -d",
    ] {
        output.push_str(example);
        output.push('\n');
    }
    output
}

fn menu_help(node: &'static menu::MenuNode) -> String {
    let mut output = String::new();
    output.push_str(&format!(
        "Menu / 编号: {}  {} / {}\nSection / 信息域: {} ({})\n",
        node.code,
        node.zh,
        node.en,
        node.section.name(),
        node.section.letters()
    ));
    if node.all_section {
        output.push_str("Shows the complete section. / 显示该信息域的完整内容。\n");
    } else {
        if !node.fields.is_empty() {
            output.push_str(&format!("Fields / 字段: {}\n", node.fields.join(", ")));
        }
        if !node.tables.is_empty() {
            let tables: Vec<&str> = node
                .tables
                .iter()
                .map(|table| {
                    if table.is_empty() {
                        "main table"
                    } else {
                        table
                    }
                })
                .collect();
            output.push_str(&format!("Tables / 表格: {}\n", tables.join(", ")));
        }
        if !node.columns.is_empty() {
            output.push_str(&format!("Columns / 列: {}\n", node.columns.join(", ")));
        }
        if !node.rows.is_empty() {
            for (column, value) in node.rows {
                output.push_str(&format!("Filter / 过滤: {column}={value}\n"));
            }
        }
    }
    output.push_str(&format!(
        "\nExamples / 示例:\n  mi {}\n  mi {} -j\n",
        node.code, node.code
    ));
    if node.section == Sections::APP {
        output.push_str(&format!("  mi {} --process firefox -lock2\n", node.code));
    }
    output.push_str("\nBare mi prints the full numbered index.\n裸 mi 显示完整编号菜单。\n");
    output
}

fn command_help(command: Command) -> String {
    let mut output = String::new();
    match command {
        Command::Monitor => {
            return "Usage: mi monitor <TARGET...> [options]\n用法：mi monitor <目标...> [选项]\n\n\
Follow an application, window, process or PID and include descendants (all by default).\n\
跟踪应用、窗口、进程或 PID，并默认包含全部子进程。\n\
Options / 选项:\n  --children all|direct|none|N   子进程策略，默认 all\n  --depth N                       只包含 N 层子进程\n  --no-children                   只看目标进程\n  --pid/--process/--window/--application\n  -lock1                          每 1 秒刷新（需要终端）\n\n\
Examples / 示例:\n  mi monitor steam\n  mi monitor steam -lock1\n  mi monitor --window YouTube --children direct\n  mi monitor --pid 1234 --depth 2 -lock1\n"
                .to_string();
        }
        Command::Index => {
            return "Usage: mi [CODE|NAME] [options]\n用法：mi [编号|英文] [选项]\n\n\
Bare mi prints the numbered bilingual index. mi 01 / mi system shows system data; mi 0101 / mi hostname shows one field.\n\
裸 mi 显示编号菜单；mi 01 / mi system 显示系统数据；mi 0101 / mi hostname 显示单个字段。\n\n\
Examples / 示例:\n  mi\n  mi 01\n  mi 0101\n  mi hostname\n  mi windows\n  mi 20\n  mi all -j\n"
                .to_string();
        }
        Command::Help => {
            return "Usage: mi help [COMMAND] [ITEM]\n用法：mi help [命令] [子项]\n\n\
Show general or command-specific help. Append --help or ? to a composed command to see the resolved combination.\n\
显示通用或命令帮助；在组合命令末尾加 --help 或 ? 可查看解析后的组合。\n\
Examples / 示例:\n  mi help\n  mi help app\n  mi help cpu usage\n  mi app cpu -lock2 --help\n"
                .to_string();
        }
        Command::Explain => {
            return "Usage: mi explain <problem-code|command|item>\n用法：mi explain <问题代码|命令|子项>\n\n\
Explain a problem and print read-only inspection commands.\n\
解释问题并给出只读排查命令。\n\
Examples / 示例:\n  mi explain pci.no_driver\n  mi explain cpu.usage\n  mi explain problem\n"
                .to_string();
        }
        Command::Version => {
            return "Usage: mi version\n用法：mi version\n\nShow version, schema and platform.\n显示版本、报告 schema 与平台。\n".to_string();
        }
        Command::License => {
            return "Usage: mi license\n用法：mi license\n\nShow the MIT license.\n显示 MIT 许可证。\n".to_string();
        }
        Command::Caps => {
            return "Usage: mi caps\n用法：mi caps\n\nShow sections, backend and features available here.\n显示当前平台支持的信息域、后端和功能。\n".to_string();
        }
        Command::Config => {
            return "Usage: mi config [--init] [--force] [--config PATH]\n用法：mi config [--init] [--force] [--config PATH]\n\nShow resolved configuration and path. --init writes mode-0600 defaults without a token.\n显示最终配置与路径；--init 写入 0600 默认配置，不包含 token。\n".to_string();
        }
        Command::SelfTest => {
            return "Usage: mi selftest\n用法：mi selftest\n\nRun internal model, privacy and collector checks.\n运行数据模型、隐私和采集器自检。\n".to_string();
        }
        Command::Serve => {
            return "Usage: mi serve [options]\n用法：mi serve [选项]\n\nRun the JSON API and dashboard (default 127.0.0.1:8787).\n启动 JSON API 与网页仪表盘（默认 127.0.0.1:8787）。\nNon-loopback binds require a token. 非回环地址必须提供 token。\n\nExamples / 示例:\n  mi serve\n  mi serve -p 9000 --open\n  mi serve -b 0.0.0.0 --allow-origin https://example.com\n"
                .to_string();
        }
        Command::Ui => {
            return "Usage: mi ui [--panel NAME ...] [options]\n用法：mi ui [--panel 面板 ...] [选项]\n\nOpen one or more dashboard windows. Panels: overview, system, cpu, memory, gpu, disk, network, display, sensor, battery, device, driver, app, problem, health.\n打开一个或多个仪表盘窗口。\n\nExamples / 示例:\n  mi ui --panel cpu --panel device\n  mi ui --panel app --window-size 600x900\n"
                .to_string();
        }
        Command::Watch => {
            return "Usage: mi watch [MAIN...] [items...] [-i SECONDS]\n用法：mi watch [信息域...] [子项...] [-i 秒]\n\nRefresh a terminal view. Use --lock or -lockN to pin a focused live view.\n周期刷新终端视图；--lock 或 -lockN 可锁定焦点视图。\n\nExamples / 示例:\n  mi watch cpu -i 1\n  mi app --process firefox cpu -lock2\n"
                .to_string();
        }
        Command::Export => {
            return "Usage: mi export [MAIN...] [items...] [-o PATH] [--format NAME]\n用法：mi export [信息域...] [子项...] [-o 路径] [--format 格式]\n\nWrite a report; format inferred from extension.\n导出报告；格式可由扩展名推断。\n".to_string();
        }
        _ => {}
    }

    output.push_str(&format!(
        "Usage: mi {name} [MAIN...] [items...] [secondary...] [-flags...]\n用法：mi {name} [信息域...] [子项...] [短参数...] [-选项...]\n\n{zh}\n{en}\n",
        name = command.name(),
        zh = command.description_zh(),
        en = command.description()
    ));
    if command.is_data() {
        output.push_str(&format!(
            "\nDefault sections / 默认信息域: {} ({})\n",
            command.default_sections().letters(),
            command.default_sections().names().join(", ")
        ));
    }
    if command.default_sections().len() == 1 {
        output.push_str(
            "\nSub-items / 子项 (use --item or a bare unique name; 子项可用 --item 或裸名称):\n",
        );
        output.push_str(&items::section_help(command.default_sections()));
    }
    output.push_str("\nExamples / 示例:\n");
    match command {
        Command::Cpu => output.push_str(
            "  mi cpu\n  mi cpu d\n  mi cpu usage\n  mi cpu usage --lang both -j\n  mi cpu --item cpu.freq\n",
        ),
        Command::App => output.push_str(
            "  mi app\n  mi app --pid 1234\n  mi app --process firefox cpu -lock2\n  mi app --window YouTube --item app.window -lock1\n  mi app --application code --lang both\n",
        ),
        Command::Device => output.push_str(
            "  mi device\n  mi device pci\n  mi device --item device.usb -d\n  mi device -f network\n",
        ),
        Command::Problem => output.push_str(
            "  mi problem\n  mi problem warning\n  mi problem -d\n  mi explain pci.no_driver\n",
        ),
        Command::All => output.push_str("  mi all\n  mi all A -j\n  mi all cpu.usage\n  mi all problem warning\n"),
        Command::Summary => output.push_str("  mi summary\n  mi summary -j\n  mi summary -d\n"),
        _ => output.push_str(&format!(
            "  mi {}\n  mi {} -j\n  mi {} --help\n",
            command.name(),
            command.name(),
            command.name()
        )),
    }
    output.push_str(
        "\nAppend --help or ? to a composed command for resolved help.\n在组合命令末尾加 --help 或 ? 查看组合帮助。\n",
    );
    output
}

fn general() -> String {
    let mut output = String::new();
    output.push_str(&format!(
        "my-info {} — 跨平台系统与硬件信息 / cross-platform system and hardware information\n\n",
        env!("CARGO_PKG_VERSION")
    ));
    output.push_str("Usage / 用法:\n");
    output.push_str("  mi [COMMAND] [MAIN...] [items...] [secondary...] [-flags...]\n");
    output
        .push_str("  mi <CODE|NAME>                   编号/英文菜单 / numbered or English menu\n");
    output.push_str("  mi COMMAND ... --help | ?        resolved combination help / 组合帮助\n");
    output.push_str("  mi explain <problem-code|item>  diagnostics / 诊断\n\n");

    output.push_str("Commands / 命令:\n");
    for (names, command) in [
        ("index, menu, tree", Command::Index),
        ("monitor, focus, target", Command::Monitor),
        ("summary, sum", Command::Summary),
        ("all, everything", Command::All),
        ("system, sys, os", Command::System),
        ("cpu, proc", Command::Cpu),
        ("memory, mem, ram", Command::Memory),
        ("gpu, graphics", Command::Gpu),
        ("disk, storage, drive", Command::Disk),
        ("network, net, nic", Command::Network),
        ("display, screen, monitors", Command::Display),
        ("sensor, temp, thermal", Command::Sensor),
        ("battery, bat", Command::Battery),
        ("device, dev, hw", Command::Device),
        ("driver, drv", Command::Driver),
        ("app, apps, ps", Command::App),
        ("problem, prob, issue", Command::Problem),
        ("health, hlt", Command::Health),
        ("explain, why, inspect", Command::Explain),
        ("serve, srv", Command::Serve),
        ("ui, gui, win", Command::Ui),
        ("watch, mon", Command::Watch),
        ("export, exp", Command::Export),
        ("caps, features", Command::Caps),
        ("config, cfg", Command::Config),
        ("version, ver", Command::Version),
        ("help, h, ?", Command::Help),
        ("selftest, test", Command::SelfTest),
        ("license, lic", Command::License),
    ] {
        output.push_str(&format!(
            "  {names:<27} {} / {}\n",
            command.description_zh(),
            command.description()
        ));
    }

    output.push_str(
        "\nMAIN parameters — information domains / 信息域 (uppercase, combine / 大写可组合):\n",
    );
    for (letter, name, zh, en) in [
        ('A', "all", "全部", "every section"),
        ('S', "system", "系统", "OS, firmware, board"),
        ('C', "cpu", "处理器", "processor"),
        ('M', "memory", "内存", "RAM and swap"),
        ('G', "gpu", "显卡", "graphics"),
        ('D', "disk", "磁盘", "block devices and filesystems"),
        ('N', "network", "网络", "interfaces and addresses"),
        ('V', "display", "显示", "monitors and connectors"),
        ('T', "sensor", "传感器", "temperatures, fans, power"),
        ('B', "battery", "电池", "AC and batteries"),
        ('E', "device", "设备", "PCI/USB/platform inventory"),
        ('R', "driver", "驱动", "modules and bound drivers"),
        ('W', "app", "应用", "applications, processes, windows"),
        (
            'P',
            "problem",
            "问题",
            "unbound, unknown or faulty hardware",
        ),
        ('H', "health", "健康", "aggregated checks"),
    ] {
        output.push_str(&format!("  {letter}  {name:<9} {zh} / {en}\n"));
    }

    output.push_str("\nSub-items / 子项:\n");
    output.push_str("  mi cpu usage        focus CPU usage / 只看 CPU 使用率\n");
    output.push_str("  mi app cpu          focus process CPU / 只看进程 CPU\n");
    output.push_str("  mi display fps      refresh rate / 刷新率\n");
    output.push_str("  mi device pci       only PCI devices / 只看 PCI 设备\n");
    output.push_str("  mi problem warning  warnings only / 只看警告\n");
    output.push_str("  mi help cpu         list CPU sub-items / 列出 CPU 子项\n");
    output.push_str("  Qualified form: cpu.usage, app.window, sensor.temp / 限定形式\n");

    output.push_str("\nTargets and live lock / 目标与实时锁定:\n");
    output.push_str("  --pid <pid>             select process / 选择进程\n");
    output.push_str("  --process <name>        process name/command / 进程名\n");
    output.push_str("  --window <text>         window title/class / 窗口标题或类\n");
    output.push_str("  --application <name>    application name / 应用名\n");
    output.push_str(
        "  --lock, -lock2, -k2     pin and refresh every N seconds / 锁定并每 N 秒刷新\n",
    );

    output.push_str("\nsecondary parameters — output and behaviour / 输出与行为 (lowercase, combine / 小写可组合):\n");
    for (letters, zh, en) in [
        (
            "j c m h t p",
            "格式：JSON、CSV、Markdown、HTML、文本、纯文本",
            "format: JSON, CSV, Markdown, HTML, text, plain",
        ),
        (
            "b d a",
            "详细度：简略、详细、全部",
            "detail: brief, detail, all",
        ),
        (
            "n q v w",
            "无色、安静、诊断、刷新",
            "no colour, quiet, verbose, watch",
        ),
        (
            "s r",
            "严格隐私、显示原始标识",
            "strict privacy, reveal identifiers",
        ),
    ] {
        output.push_str(&format!("  {letters:<14} {zh}\n                 {en}\n"));
    }

    output.push_str("\nOptions / 选项:\n");
    for (option, zh, en) in option_rows() {
        output.push_str(&format!("  {option:<29} {zh}\n"));
        if en != zh {
            output.push_str(&format!("  {:<29} {en}\n", ""));
        }
    }

    output.push_str("\nExamples / 示例:\n");
    output.push_str("  mi                              # 完整报告 / complete report\n");
    output.push_str("  mi summary                      # 简短概览 / short overview\n");
    output.push_str("  mi cpu usage --lang both        # 双语使用率 / bilingual usage\n");
    output.push_str("  mi app --process firefox cpu -lock2  # 每 2 秒刷新进程 CPU\n");
    output.push_str("  mi app --window YouTube --item app.window -lock1\n");
    output.push_str("  mi display fps -lock2           # 锁定刷新率\n");
    output.push_str("  mi problem -d                   # 问题详情 + 排查方法\n");
    output.push_str("  mi explain pci.no_driver        # 具体问题排查命令\n");
    output.push_str("  mi cpu usage --help             # 组合帮助\n");
    output.push_str("  mi export -o report.json        # 导出 JSON\n\n");
    output.push_str("Privacy / 隐私: complete values are shown by default; --strict masks identifiers.\n默认完整显示本机信息；--strict 才主动遮蔽标识符。\n");
    output.push_str("Install, uninstall and update: see README / 安装、卸载与更新见 README。\n");
    output
}

fn option_rows() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        (
            "-h, --help",
            "显示帮助；组合命令末尾可用",
            "show help; works at the end of a composition",
        ),
        ("-V, --version", "显示版本", "show version"),
        ("-j, --json", "JSON 输出", "JSON output"),
        ("-c, --csv", "CSV 输出", "CSV output"),
        ("-m, --markdown", "Markdown 输出", "Markdown output"),
        ("--html", "HTML 输出", "HTML output"),
        (
            "--format <name>",
            "text/plain/json/csv/markdown/html",
            "text, plain, json, csv, markdown, html",
        ),
        (
            "--level <name>",
            "brief/normal/detail/all",
            "brief, normal, detail, all",
        ),
        (
            "--sections <list>",
            "按名称或字母选择信息域",
            "select sections by name or letter",
        ),
        (
            "--item, -I <name>",
            "选择子项，可重复；如 cpu.usage",
            "select sub-items, repeatable; e.g. cpu.usage",
        ),
        (
            "--pid <pid>",
            "按 PID 选择进程，可逗号分隔",
            "select process by PID, comma-separated",
        ),
        (
            "--process <name>",
            "按进程名/命令选择",
            "select by process name/command",
        ),
        (
            "--window <text>",
            "按窗口标题/类选择",
            "select by window title/class",
        ),
        (
            "--application <name>",
            "按应用名选择",
            "select by application name",
        ),
        (
            "--lock[=N], -lockN",
            "锁定焦点并每 N 秒刷新，隐含 watch",
            "pin focus and refresh every N seconds; implies watch",
        ),
        (
            "--lang <auto|en|zh|both>",
            "输出语言；帮助始终双语",
            "output language; help stays bilingual",
        ),
        (
            "--privacy <mode>",
            "standard 或 strict",
            "standard or strict",
        ),
        ("--color <mode>", "auto/always/never", "auto, always, never"),
        (
            "--device-limit <n>",
            "设备清单上限 1-100000",
            "inventory device cap 1-100000",
        ),
        (
            "--cpu-sample-ms <n>",
            "CPU/进程采样窗口 0-2000",
            "CPU/process sample window 0-2000",
        ),
        (
            "--cache-ttl <ms>",
            "服务端缓存 0-60000",
            "server cache TTL 0-60000",
        ),
        (
            "--rate-limit <n>",
            "每 IP 每分钟请求数",
            "requests/minute/IP",
        ),
        (
            "-b, --bind <ip>",
            "监听地址，默认 127.0.0.1",
            "bind address, default 127.0.0.1",
        ),
        (
            "-p, --port <port>",
            "端口；0 为随机空闲端口",
            "port; 0 picks a free port",
        ),
        (
            "-t, --token <token>",
            "API token；非回环必需",
            "API token; required for non-loopback",
        ),
        (
            "--allow-origin <origin>",
            "明确 CORS 来源，不能为 *",
            "explicit CORS origin, never *",
        ),
        (
            "-i, --refresh <seconds>",
            "刷新间隔；0 关闭 UI 自动刷新",
            "refresh interval; 0 disables UI auto refresh",
        ),
        (
            "-f, --filter <text>",
            "过滤设备/驱动/问题/进程/窗口行",
            "filter device/driver/problem/process/window rows",
        ),
        (
            "-L, --limit <n>",
            "设备/进程清单上限",
            "inventory/process cap",
        ),
        (
            "-o, --output <path>",
            "写入文件，按扩展名推断格式",
            "write file; infer format from extension",
        ),
        ("--panel <name>", "UI 面板，可重复", "UI panel, repeatable"),
        ("--window-size <WxH>", "窗口尺寸", "window size"),
        ("--title <text>", "窗口标题提示", "window title hint"),
        (
            "--app / --no-app",
            "Chromium 应用窗口",
            "Chromium app window",
        ),
        (
            "--open / --no-open",
            "serve/ui 打开浏览器",
            "open browser for serve/ui",
        ),
        (
            "--init / --force",
            "写入/覆盖默认配置",
            "write/overwrite default config",
        ),
        ("--config <path>", "指定配置文件", "alternate config file"),
        ("--no-config", "忽略配置文件", "ignore config file"),
        ("--compact", "紧凑 JSON", "compact JSON"),
        (
            "--strict / --reveal",
            "严格隐私 / 显示原始标识",
            "strict privacy / reveal identifiers",
        ),
        ("-n, --no-color", "关闭 ANSI 颜色", "disable ANSI colour"),
        (
            "-q, --quiet",
            "隐藏标题和注释",
            "suppress headings and notes",
        ),
        ("-v, --verbose", "采集耗时等诊断", "verbose diagnostics"),
        ("-w, --watch", "终端周期刷新", "terminal refresh mode"),
    ]
}

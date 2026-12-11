//! Terminal renderer with optional ANSI colour.

use crate::util;

use super::RenderOptions;
use super::view::{SectionView, TableView, View};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const CYAN: &str = "\x1b[36m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const GREEN: &str = "\x1b[32m";

pub fn render(view: &View, options: &RenderOptions, plain: bool) -> String {
    let color = options.color && !plain;
    let mut output = String::new();

    if !options.quiet {
        let title = format!("{} {}", view.title, env!("CARGO_PKG_VERSION"));
        output.push_str(&paint(color, BOLD, &title));
        output.push('\n');
        for line in &view.subtitle {
            output.push_str(&paint(color, DIM, line));
            output.push('\n');
        }
        if view.lock {
            output.push_str(&paint(color, YELLOW, "🔒 LOCKED / 已锁定"));
            output.push('\n');
        }
        output.push('\n');
    }

    for (index, section) in view.sections.iter().enumerate() {
        if index > 0 {
            output.push('\n');
        }
        render_section(&mut output, section, options, plain, color);
    }

    if !options.quiet && !view.notes.is_empty() {
        output.push('\n');
        output.push_str(&paint(color, BOLD, &view.language.label("Notes")));
        output.push('\n');
        for note in &view.notes {
            let note = util::sanitize_line(note);
            output.push_str(&format!("  - {note}\n"));
        }
    }

    output
}

fn render_section(
    output: &mut String,
    section: &SectionView,
    options: &RenderOptions,
    plain: bool,
    color: bool,
) {
    if !section.title.is_empty() {
        output.push_str(&paint(color, BOLD, &section.title));
        output.push('\n');
        if !plain {
            output.push_str(&paint(
                color,
                DIM,
                &"─".repeat(section.title.chars().count().min(options.width)),
            ));
            output.push('\n');
        }
    }

    let label_width = section
        .fields
        .iter()
        .map(|(label, _)| label.chars().count())
        .max()
        .unwrap_or(0)
        .min(24);

    for (label, value) in &section.fields {
        let padding = " ".repeat(label_width.saturating_sub(label.chars().count()));
        let label = format!("{label}{padding}");
        let value = util::sanitize_line(value);
        output.push_str(&format!(
            "{}  {}\n",
            paint(color, DIM, &label),
            paint_value(color, &value)
        ));
    }

    for table in &section.tables {
        render_table(output, table, options, plain, color);
    }

    for message in &section.messages {
        let message = util::sanitize_line(message);
        output.push_str(&format!("  {}\n", paint(color, DIM, &message)));
    }
}

fn render_table(
    output: &mut String,
    table: &TableView,
    options: &RenderOptions,
    plain: bool,
    color: bool,
) {
    if table.rows.is_empty() {
        return;
    }
    if let Some(title) = &table.title {
        output.push('\n');
        output.push_str(&paint(color, BOLD, title));
        output.push('\n');
    }

    let columns = table.columns.len().max(1);
    let available = options
        .width
        .saturating_sub(2 * columns.saturating_sub(1))
        .max(20);
    let cap = (available / columns).clamp(6, 40);
    let mut widths: Vec<usize> = table
        .columns
        .iter()
        .map(|column| display_width(column).min(cap))
        .collect();
    for row in &table.rows {
        for (index, cell) in row.iter().enumerate() {
            if index < widths.len() {
                widths[index] = widths[index].max(display_width(cell).min(cap));
            }
        }
    }

    let header: Vec<String> = table
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| pad(cell(column, widths[index]), widths[index]))
        .collect();
    output.push_str(&paint(color, BOLD, &header.join("  ")));
    output.push('\n');
    if !plain {
        let line: Vec<String> = widths.iter().map(|width| "─".repeat(*width)).collect();
        output.push_str(&paint(color, DIM, &line.join("  ")));
        output.push('\n');
    }

    for row in &table.rows {
        let cells: Vec<String> = (0..table.columns.len())
            .map(|index| {
                let value = row.get(index).map(String::as_str).unwrap_or("");
                let value = pad(cell(value, widths[index]), widths[index]);
                if color {
                    colorize_cell(value, row.get(index).map(String::as_str).unwrap_or(""))
                } else {
                    value
                }
            })
            .collect();
        output.push_str(cells.join("  ").trim_end());
        output.push('\n');
    }
}

fn cell(value: &str, width: usize) -> String {
    util::truncate_chars(&util::sanitize_line(value), width)
}

fn pad(value: String, width: usize) -> String {
    let length = value.chars().count();
    if length >= width {
        value
    } else {
        format!("{value}{}", " ".repeat(width - length))
    }
}

fn display_width(value: &str) -> usize {
    value.chars().count()
}

fn colorize_cell(padded: String, raw: &str) -> String {
    let color = status_color(raw);
    match color {
        Some(code) => format!("{code}{padded}{RESET}"),
        None => padded,
    }
}

fn paint_value(color: bool, value: &str) -> String {
    if !color {
        return value.to_string();
    }
    match status_color(value) {
        Some(code) => format!("{code}{value}{RESET}"),
        None => value.to_string(),
    }
}

fn status_color(value: &str) -> Option<&'static str> {
    let value = value.trim().to_ascii_lowercase();
    match value.as_str() {
        "critical" | "error" | "unhealthy" => Some(RED),
        "warning" | "unbound" | "disabled" | "degraded" | "warm" => Some(YELLOW),
        "ok" | "healthy" | "connected" | "up" | "enabled" | "full" | "charging" => Some(GREEN),
        "info" => Some(CYAN),
        _ => None,
    }
}

fn paint(color: bool, style: &str, text: &str) -> String {
    if color {
        format!("{style}{text}{RESET}")
    } else {
        text.to_string()
    }
}

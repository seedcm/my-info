//! 中文：把同一份 Report 渲染为 text/JSON/CSV/Markdown/HTML。
//!
//! Render a report as text, JSON, CSV, Markdown or HTML.

use crate::error::Result;
use crate::lang::Language;
use crate::model::Report;
use crate::sections::Level;

mod csv;
mod html;
mod markdown;
mod text;
mod view;

pub use view::{SectionView, TableView, View};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Format {
    #[default]
    Text,
    Plain,
    Json,
    Csv,
    Markdown,
    Html,
}

impl Format {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "text" | "table" | "t" => Self::Text,
            "plain" | "p" => Self::Plain,
            "json" | "j" => Self::Json,
            "csv" | "c" => Self::Csv,
            "markdown" | "md" | "m" => Self::Markdown,
            "html" | "h" => Self::Html,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Plain => "plain",
            Self::Json => "json",
            Self::Csv => "csv",
            Self::Markdown => "markdown",
            Self::Html => "html",
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Text | Self::Plain => "txt",
            Self::Json => "json",
            Self::Csv => "csv",
            Self::Markdown => "md",
            Self::Html => "html",
        }
    }

    pub const fn mime(self) -> &'static str {
        match self {
            Self::Text | Self::Plain => "text/plain; charset=utf-8",
            Self::Json => "application/json; charset=utf-8",
            Self::Csv => "text/csv; charset=utf-8",
            Self::Markdown => "text/markdown; charset=utf-8",
            Self::Html => "text/html; charset=utf-8",
        }
    }

    pub const fn is_json(self) -> bool {
        matches!(self, Self::Json)
    }
}

#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub color: bool,
    pub width: usize,
    pub filter: Option<String>,
    pub quiet: bool,
    pub compact: bool,
    pub level: Level,
    /// Canonical sub-item keys ("cpu.usage"). Empty means the full section.
    pub items: Vec<String>,
    pub language: Language,
    pub lock: bool,
    /// Numbered menu focus, when invoked as `mi 0101` / `mi hostname`.
    pub menu: Option<&'static crate::menu::MenuNode>,
    /// Focused monitor output (target process tree + hardware summary).
    pub monitor: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            color: false,
            width: 100,
            filter: None,
            quiet: false,
            compact: false,
            level: Level::Normal,
            items: Vec::new(),
            language: Language::Auto,
            lock: false,
            menu: None,
            monitor: false,
        }
    }
}

/// Render a report using the requested format.
pub fn render(report: &Report, format: Format, options: &RenderOptions) -> Result<String> {
    if format.is_json() {
        let json = if options.compact {
            serde_json::to_string(report)?
        } else {
            serde_json::to_string_pretty(report)?
        };
        return Ok(format!("{json}\n"));
    }
    let view = view::build(report, options);
    Ok(match format {
        Format::Text => text::render(&view, options, false),
        Format::Plain => text::render(&view, options, true),
        Format::Csv => csv::render(&view),
        Format::Markdown => markdown::render(&view),
        Format::Html => html::render(&view),
        Format::Json => unreachable!(),
    })
}

/// Render only the JSON representation.
pub fn to_json(report: &Report, pretty: bool) -> Result<String> {
    let json = if pretty {
        serde_json::to_string_pretty(report)?
    } else {
        serde_json::to_string(report)?
    };
    Ok(json)
}

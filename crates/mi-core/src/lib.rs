#![forbid(unsafe_code)]
#![doc = r#"
mi-core — the collection engine behind the `mi` command.

The crate is deliberately dependency-light and uses only `std`, `serde` and
`serde_json`. Data is modelled as a single [`Report`] that can be serialised
to stable JSON and rendered to text, CSV, Markdown or HTML.

Platform backends live in [`collectors`]: Linux (including Android and
OpenHarmony) reads `/proc` and `/sys` directly, Windows uses a fixed,
non-interactive PowerShell/CIM query, and every other platform gets a small
fallback report. Collectors never execute user-supplied commands and never
make network requests.
"#]

pub mod collectors;
pub mod context;
pub mod diagnostics;
pub mod engine;
pub mod error;
pub mod hwdb;
pub mod inspect;
pub mod items;
pub mod lang;
pub mod menu;
pub mod model;
pub mod privacy;
pub mod render;
pub mod sections;
pub mod time;
pub mod util;

pub use context::Context;
pub use engine::{Engine, Request};
pub use error::{Error, Result};
pub use inspect::{ChildPolicy, Targets};
pub use lang::Language;
pub use menu::MenuNode;
pub use model::Report;
pub use privacy::{Privacy, PrivacyMode};
pub use sections::{Level, Sections};

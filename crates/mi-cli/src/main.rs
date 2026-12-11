mod app;
mod args;
mod browser;
mod commands;
mod config;
mod help;
mod server;

use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    match commands::run(raw) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("mi: {error}");
            ExitCode::from(error.code())
        }
    }
}

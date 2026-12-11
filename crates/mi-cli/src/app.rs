//! Application error type with stable exit codes.

use std::fmt;

#[derive(Debug, Clone)]
pub struct AppError {
    message: String,
    code: u8,
}

impl AppError {
    pub fn usage(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: 2,
        }
    }

    pub fn runtime(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: 1,
        }
    }

    pub fn code(&self) -> u8 {
        self.code
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        Self::runtime(value.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(value: serde_json::Error) -> Self {
        Self::runtime(value.to_string())
    }
}

impl From<mi_core::Error> for AppError {
    fn from(value: mi_core::Error) -> Self {
        Self::runtime(value.to_string())
    }
}

pub type Result<T> = std::result::Result<T, AppError>;

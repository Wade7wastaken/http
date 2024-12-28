use std::fmt::Display;

use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub struct HttpError {
    pub code: u32,
    pub reason: String,
}

pub fn http_err(code: u32, reason: String) -> HttpError {
    HttpError { code, reason }
}

impl Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)
    }
}

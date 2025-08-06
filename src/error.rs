use std::fmt::Display;

use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub struct HttpError {
    pub code: u16,
    pub body: String,
}

pub fn http_err(code: u16, body: String) -> HttpError {
    HttpError { code, body }
}

impl Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.body)
    }
}

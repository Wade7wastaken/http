use std::fmt::Display;

use thiserror::Error;

pub type Res<T> = Result<T, HttpError>;

#[derive(Debug, Error, Clone)]
pub struct HttpError {
    pub code: u16,
    pub body: String,
}

pub fn http_err<S: AsRef<str>>(code: u16, body: S) -> HttpError {
    HttpError {
        code,
        body: body.as_ref().to_string(),
    }
}

impl Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.body)
    }
}

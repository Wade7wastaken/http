use std::collections::HashMap;

use itertools::Itertools;

use crate::error::{http_err, HttpError};

pub struct Response {
    pub http_version: String,
    pub code: u32,
    pub header_fields: HashMap<String, String>,
    pub body: Option<String>,
}

impl Response {
    /// Sets the Content-Length property
    pub fn new(
        http_version: String,
        code: u32,
        mut header_fields: HashMap<String, String>,
        body: Option<String>,
    ) -> Response {
        if let Some(ref body_str) = body {
            header_fields.insert("Content-Length".into(), body_str.len().to_string());
        }
        Response {
            http_version,
            code,
            header_fields,
            body,
        }
    }

    pub fn stringify(self) -> Result<String, HttpError> {
        let code_map = HashMap::from([
            (200, "OK"),
            (201, "CREATED"),
            (204, "NO CONTENT"),
            (400, "BAD REQUEST"),
            (404, "NOT FOUND"),
            (411, "LENGTH REQUIRED"),
            (500, "INTERNAL SERVER ERROR"),
        ]);

        let header_line = format!(
            "{} {} {}",
            self.http_version,
            self.code,
            code_map.get(&self.code).ok_or(http_err(
                500,
                format!("Couldn't find text for error code {}", self.code)
            ))?
        );

        let header_fields = self
            .header_fields
            .into_iter()
            .map(|(k, v)| format!("{}: {}", k, v))
            .join("\r\n");

        Ok(format!(
            "{}\r\n{}\r\n\r\n{}",
            header_line,
            header_fields,
            self.body.unwrap_or("".into())
        ))
    }
}

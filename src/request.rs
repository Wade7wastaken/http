use std::{
    collections::HashMap,
    io::{BufRead as _, BufReader},
    net::TcpStream,
};

use itertools::Itertools;

use crate::error::{http_err, HttpError};

#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub http_version: String,
    pub header_fields: HashMap<String, String>,
    pub body: Option<String>,
}

pub fn parse_request(stream: &TcpStream) -> Result<Request, HttpError> {
    let buf_reader = BufReader::new(stream);
    let mut http_request_lines = buf_reader
        .lines()
        .map(|result| result.map_err(|err| http_err(400, format!("Invalid utf-8: {}", err))))
        .take_while(|line| line.as_ref().map(|l| !l.is_empty()).unwrap_or(false));

    let start_line = http_request_lines
        .next()
        .ok_or(http_err(400, "No start-line".into()))??;

    let (method, path, http_version) = start_line
        .split_whitespace()
        .map(|s| s.to_string())
        .collect_tuple()
        .ok_or(http_err(400, "Not enough words in start-line".into()))?;

    let header_fields = http_request_lines
        .map(|s| {
            s?.split(": ")
                .map(|s| s.to_string())
                .collect_tuple()
                .ok_or(http_err(400, "Malformed header field".into()))
        })
        .collect::<Result<_, _>>()?;

    Ok(Request {
        method,
        path,
        http_version,
        header_fields,
        body: None,
    })
}

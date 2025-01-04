use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader, Read},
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

impl Request {
    fn next_line(buf_reader: &mut BufReader<&mut TcpStream>) -> io::Result<String> {
        let mut buf = String::new();
        buf_reader.read_line(&mut buf)?;
        Ok(buf.trim().to_string())
    }

    pub fn parse(stream: &mut TcpStream) -> Result<Request, HttpError> {
        let mut buf_reader = BufReader::new(stream);

        let start_line = Self::next_line(&mut buf_reader).unwrap();

        let (method, path, http_version) = start_line
            .split_whitespace()
            .map(|s| s.to_string())
            .collect_tuple()
            .ok_or(http_err(400, "Not enough words in start-line".into()))?;

        let mut header_line = Self::next_line(&mut buf_reader)
            .map_err(|err| http_err(400, format!("Expected start line: {err}")))?;

        let mut header_fields: HashMap<String, String> = HashMap::new();

        while !header_line.is_empty() {
            let (k, v) = header_line
                .split(": ")
                .map(|s| s.to_string())
                .collect_tuple()
                .ok_or(http_err(400, format!("Invalid header: {header_line}")))?;

            header_fields.insert(k, v);

            header_line = Self::next_line(&mut buf_reader)
                .map_err(|err| http_err(400, format!("Expected header line: {err}")))?;
        }

        let content_length = header_fields
            .get("Content-Length")
            .unwrap_or(&"0".into())
            .parse()
            .map_err(|err| http_err(400, format!("Failed to parse Content-Length: {err}")))?;

        let body = if content_length == 0 {
            None
        } else {
            let mut body = String::new();

            buf_reader
                .take(content_length)
                .read_to_string(&mut body)
                .map_err(|err| http_err(400, format!("Invalid UTF-8 in body: {err}")))?;

            Some(body)
        };

        Ok(Request {
            method,
            path,
            http_version,
            header_fields,
            body,
        })
    }
}

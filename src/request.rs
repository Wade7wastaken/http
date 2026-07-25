use std::{
    collections::HashMap,
    fmt::Display,
    io::{self, BufRead, BufReader, Read},
    net::TcpStream,
    str::FromStr,
};

use itertools::Itertools;

use crate::error::{http_err, HttpError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestMethod {
    Get,
    Head,
    Options,
    Trace,
    Put,
    Delete,
    Post,
    Patch,
    Connect,
}

impl Display for RequestMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Get => write!(f, "GET"),
            Self::Head => write!(f, "HEAD"),
            Self::Options => write!(f, "OPTIONS"),
            Self::Trace => write!(f, "TRACE"),
            Self::Put => write!(f, "PUT"),
            Self::Delete => write!(f, "DELETE"),
            Self::Post => write!(f, "POST"),
            Self::Patch => write!(f, "PATCH"),
            Self::Connect => write!(f, "CONNECT"),
        }
    }
}

impl FromStr for RequestMethod {
    type Err = HttpError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "GET" => Ok(Self::Get),
            "HEAD" => Ok(Self::Head),
            "OPTIONS" => Ok(Self::Options),
            "TRACE" => Ok(Self::Trace),
            "PUT" => Ok(Self::Put),
            "DELETE" => Ok(Self::Delete),
            "POST" => Ok(Self::Post),
            "PATCH" => Ok(Self::Patch),
            "CONNECT" => Ok(Self::Connect),
            _ => Err(http_err(501, format!("Unknown HTTP method '{s}'"))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Request {
    pub method: RequestMethod,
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

        let (method_str, path, http_version) = start_line
            .split_whitespace()
            .map(|s| s.to_string())
            .collect_tuple()
            .ok_or(http_err(400, "Not enough words in start-line"))?;

        let method = method_str.parse()?;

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

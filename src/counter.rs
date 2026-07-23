use std::collections::HashMap;

use crate::{
    error::{http_err, HttpError},
    request::{Request, RequestMethod},
    response::Response,
    RouteHandler2,
};

#[derive(Debug, Clone, Default)]
pub struct CounterRouteHandler {
    count: u32,
}

fn parse_hex_digit(d: u8) -> Option<u8> {
    match d {
        b'0'..=b'9' => Some(d - b'0'),
        b'a'..=b'f' => Some(d - b'a' + 10),
        b'A'..=b'F' => Some(d - b'A' + 10),
        _ => None,
    }
}

fn percent_encoding(input: &str) -> Result<String, HttpError> {
    let mut buf = vec![];
    let mut it = input.bytes();
    while let Some(b) = it.next() {
        if b != b'%' {
            buf.push(b);
            continue;
        }
        let a = parse_hex_digit(
            it.next()
                .ok_or(http_err(400, "Not enough characters after %".into()))?,
        )
        .ok_or(http_err(400, "Invalid hex digit".into()))?;
        let b = parse_hex_digit(
            it.next()
                .ok_or(http_err(400, "Not enough characters after %".into()))?,
        )
        .ok_or(http_err(400, "Invalid hex digit".into()))?;
        buf.push(a * 16 + b);
    }
    String::from_utf8(buf).map_err(|err| http_err(400, format!("Invalid utf8: {err}")))
}

fn parse_url_encoded(unparsed_body: &str) -> Result<HashMap<String, String>, HttpError> {
    unparsed_body
        .split('&')
        .map(|kv_pair| {
            let (k, v) = kv_pair.split_once("=").ok_or(http_err(
                400,
                format!("www-form-urlencoded: Invalid key-value pair: {kv_pair}"),
            ))?;
            Ok((percent_encoding(k)?, percent_encoding(v)?))
        })
        .collect()
}

impl CounterRouteHandler {
    fn handle_get(&self, request: &Request) -> Result<Option<Response>, HttpError> {
        let contents = match request.path.as_str() {
            "/counter" => {
                include_str!("../pages/index.html").replace("{{}}", &self.count.to_string())
            }
            _ => return Ok(None), // we can't handle this request, but something else might
        };
        Ok(Some(Response::new(
            "HTTP/1.1".into(),
            200,
            HashMap::new(),
            Some(contents),
        )))
    }

    fn handle_post(&mut self, request: &Request) -> Result<Option<Response>, HttpError> {
        let contents = match request.path.as_str() {
            "/increase" => {
                self.count += 1;
                include_str!("../pages/index.html").replace("{{}}", &self.count.to_string())
            }
            "/sayHello" => {
                let _ = request
                    .header_fields
                    .get("Content-Type")
                    .filter(|t| *t == "application/x-www-form-urlencoded")
                    .ok_or(http_err(
                        400,
                        "Expected Content-Type to be application/x-www-form-urlencoded".into(),
                    ))?;

                let body = parse_url_encoded(
                    request
                        .body
                        .as_ref()
                        .ok_or(http_err(400, "Expected body".into()))?,
                )?;

                let name = body
                    .get("name")
                    .ok_or(http_err(400, "I don't have your name".into()))?;

                include_str!("../pages/greeting.html").replace("{{}}", name)
            }
            _ => return Ok(None), // we can't handle this request, but something else might
        };

        Ok(Some(Response::new(
            "HTTP/1.1".into(),
            200,
            HashMap::new(),
            Some(contents),
        )))
    }
}

impl RouteHandler2 for CounterRouteHandler {
    fn handle(&mut self, request: &Request) -> Result<Option<Response>, HttpError> {
        match request.method {
            RequestMethod::Get => self.handle_get(request),
            RequestMethod::Post => self.handle_post(request),
            _ => Ok(None), // we can't handle this request, but something else might
        }
    }
}

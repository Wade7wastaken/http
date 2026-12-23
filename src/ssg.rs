use std::{collections::HashMap, fs};

use crate::{
    error::{http_err, Res},
    request::{Request, RequestMethod},
    response::Response,
    server::RouteHandler,
};

pub struct SsgRouteHandler {
    pages_path: &'static str,
}

impl SsgRouteHandler {
    pub fn new(pages_path: &'static str) -> Self {
        Self { pages_path }
    }
}

impl RouteHandler for SsgRouteHandler {
    fn handle(&mut self, request: &Request) -> Res<Option<Response>> {
        if request.method != RequestMethod::Get {
            return Err(http_err(501, "method not implemented"));
        }

        let page_path = format!("{}{}", self.pages_path, request.path); // TODO: fix ../ vuln
        let page = fs::read_to_string(page_path).map_err(|err| http_err(404, format!("{err}")))?;

        Ok(Some(Response::new(
            "HTTP/1.1".into(),
            200,
            HashMap::new(),
            Some(page),
        )))
    }
}

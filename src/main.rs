use counter::Counter;
use error::HttpError;
use get::handle_get;
use request::Request;
use response::Response;
use std::net::SocketAddr;

use crate::{
    post::handle_post,
    server::{RouterHandler, Server},
};

mod counter;
mod error;
mod get;
mod post;
mod request;
mod response;
mod server;
mod http_codes;

struct Handler;

impl RouterHandler<Counter> for Handler {
    fn get(&self, request: Request, context: &mut Counter) -> Result<Response, HttpError> {
        handle_get(request, context)
    }
    fn post(&self, request: Request, context: &mut Counter) -> Result<Response, HttpError> {
        handle_post(request, context)
    }
}

fn main() {
    let ip = SocketAddr::from(([127, 0, 0, 1], 8080));

    let context = Counter::new();

    let mut server = Server::new(ip, context, Handler);

    server.listen();
}

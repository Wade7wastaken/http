use error::HttpError;
use request::Request;
use response::Response;
use std::net::SocketAddr;

use crate::{
    counter::CounterRouteHandler, server::{Server},
};

mod counter;
mod error;
mod request;
mod response;
mod server;
mod http_codes;

trait RouteHandler2 {
    fn handle(&mut self, request: &Request) -> Result<Option<Response>, HttpError>;
}

fn main() {
    let ip = SocketAddr::from(([127, 0, 0, 1], 8080));

    let counter = CounterRouteHandler::default();

    let mut server = Server::new(ip);

    server.register_route_handler(counter);

    server.listen();
}

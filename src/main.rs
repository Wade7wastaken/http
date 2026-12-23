use std::net::SocketAddr;

use crate::{
    counter::CounterRouteHandler, middleware::Middleware, server::Server, ssg::SsgRouteHandler,
};

mod counter;
mod error;
mod http_codes;
mod middleware;
mod request;
mod response;
mod server;
mod ssg;

fn main() {
    let ip = SocketAddr::from(([127, 0, 0, 1], 8080));

    // let counter = CounterRouteHandler::default();

    let ssg = SsgRouteHandler::new("./pages");

    let mut server = Server::new(ip);

    server.register_route_handler(ssg);

    server.register_middleware(Middleware::head);

    server.listen();
}

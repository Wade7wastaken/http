use std::net::SocketAddr;

use crate::{counter::CounterRouteHandler, request::RequestMethod, server::Server};

mod counter;
mod error;
mod http_codes;
mod request;
mod response;
mod server;

fn main() {
    let ip = SocketAddr::from(([127, 0, 0, 1], 8080));

    let counter = CounterRouteHandler::default();

    let mut server = Server::new(ip);

    server.register_route_handler(counter);

    server.register_middleware(|mut request, next| {
        if request.method == RequestMethod::Head {
            request.method = RequestMethod::Get;
            let mut response = next(request)?;
            response.body = None;
            Ok(response)
        } else {
            next(request)
        }
    });

    server.register_middleware(|request, next| {
        println!("middleware 2 before");
        let res = next(request);
        println!("middleware 2 after");
        res
    });

    server.listen();
}

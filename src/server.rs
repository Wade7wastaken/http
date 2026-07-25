use std::{
    collections::HashMap,
    error::Error,
    io::Write,
    net::{SocketAddr, TcpListener, TcpStream},
    time::Instant,
};

use crate::{
    error::{http_err, HttpError},
    request::Request,
    response::Response,
};

pub trait RouteHandler {
    fn handle(&mut self, request: &Request) -> Result<Option<Response>, HttpError>;
}

type MiddlewareNext<'a> = &'a mut dyn FnMut(&Request) -> Result<Response, HttpError>;

type MiddlewareFn = dyn FnMut(&Request, MiddlewareNext<'_>) -> Result<Response, HttpError>;

pub struct Server {
    ip: SocketAddr,
    route_handlers: Vec<Box<dyn RouteHandler>>,
    middleware: Vec<Box<MiddlewareFn>>,
}

impl Server {
    pub fn new(ip: SocketAddr) -> Self {
        Self {
            ip,
            route_handlers: vec![],
            middleware: vec![],
        }
    }

    pub fn register_route_handler<H: RouteHandler + 'static>(&mut self, handler: H) {
        self.route_handlers.push(Box::new(handler));
    }

    pub fn register_middleware<
        M: FnMut(&Request, MiddlewareNext<'_>) -> Result<Response, HttpError> + 'static,
    >(
        &mut self,
        middleware: M,
    ) {
        self.middleware.push(Box::new(middleware));
    }

    pub fn listen(&mut self) -> ! {
        let listener = TcpListener::bind(self.ip).expect("Couldn't create listener");

        println!("Listening on {}", self.ip);

        for stream in listener.incoming() {
            if let Err(err) = self.incoming_connection_wrapper(stream) {
                eprintln!("Unrecoverable error: {err}. Abandoning connection");
            }
            println!("-----------------------");
        }

        unreachable!("TcpListener should never yield None");
    }

    fn incoming_connection_wrapper<T: Error + 'static>(
        &mut self,
        stream_result: Result<TcpStream, T>,
    ) -> Result<(), Box<dyn Error>> {
        let mut stream = stream_result?;
        if let Err(err) = self.handle_incoming_connection(&mut stream) {
            Self::handle_http_error(&mut stream, err)?;
        }

        Ok(())
    }

    fn handle_incoming_connection(&mut self, stream: &mut TcpStream) -> Result<(), HttpError> {
        let start = Instant::now();

        let request = Request::parse(stream)?;
        let response = self.handle_request(&request)?;

        stream
            .write_all(response.stringify()?.as_bytes())
            .map_err(|err| http_err(500, format!("Couldn't write to stream: {err}")))?;

        println!(
            "Finished {} {}: {} in {}s",
            request.method,
            request.path,
            response.code,
            start.elapsed().as_secs_f64()
        );

        Ok(())
    }

    fn handle_request(&mut self, request: &Request) -> Result<Response, HttpError> {
        if request.http_version != "HTTP/1.1" {
            return Err(http_err(505, "This server only supports HTTP/1.1"));
        }

        println!("Starting {} {}", request.method, request.path);

        Self::handle_middleware(request, &mut self.middleware, &mut self.route_handlers)
    }

    fn handle_middleware(
        request: &Request,
        middleware_rest: &mut [Box<MiddlewareFn>],
        route_handlers: &mut [Box<dyn RouteHandler>],
    ) -> Result<Response, HttpError> {
        match middleware_rest {
            [] => {
                let mut maybe_response = None;

                for route_handler in route_handlers {
                    let handled = route_handler.handle(request)?;
                    if let Some(res) = handled {
                        maybe_response = Some(res);
                        break;
                    }
                }

                maybe_response
                    .ok_or_else(|| http_err(404, "No route handler could handle this request"))
            }
            [first, rest @ ..] => first(request, &mut |request| {
                Self::handle_middleware(request, rest, route_handlers)
            }),
        }
    }

    fn handle_http_error(stream: &mut TcpStream, error: HttpError) -> Result<(), Box<dyn Error>> {
        eprintln!("Error: {error}");
        let response = Response::new(
            "HTTP/1.1".into(),
            error.code,
            HashMap::new(),
            Some(error.body),
        )
        .stringify()?;

        stream.write_all(response.as_bytes())?;

        Ok(())
    }
}

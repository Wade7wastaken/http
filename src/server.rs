use std::{
    collections::HashMap,
    error::Error,
    io::Write,
    net::{SocketAddr, TcpListener, TcpStream},
};

use crate::{
    error::{http_err, HttpError},
    request::Request,
    response::Response,
};

macro_rules! route {
    ($lower: ident, $upper: expr) => {
        fn $lower(&self, request: Request, context: &mut Context) -> Result<Response, HttpError> {
            let _ = (request, context);
            Err(http_err(501, format!("Method {} not implemented", $upper)))
        }
    };
}

pub trait RouterHandler<Context> {
    route!(get, "GET");
    route!(head, "HEAD");
    route!(options, "OPTIONS");
    route!(trace, "TRACE");
    route!(put, "PUT");
    route!(delete, "DELETE");
    route!(post, "POST");
    route!(patch, "PATCH");
    route!(connect, "CONNECT");
}

pub struct Server<Context, H: RouterHandler<Context>> {
    ip: SocketAddr,
    context: Context,
    route_handler: H,
}

impl<Context, H: RouterHandler<Context>> Server<Context, H> {
    pub fn new(ip: SocketAddr, context: Context, route_handler: H) -> Self {
        Self {
            ip,
            context,
            route_handler,
        }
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
        let request = Request::parse(stream)?;

        assert_eq!(request.http_version, "HTTP/1.1");

        println!("{} {}", request.method, request.path);

        let response = match request.method.as_str() {
            "GET" => self.route_handler.get(request, &mut self.context)?,
            "HEAD" => self.route_handler.head(request, &mut self.context)?,
            "OPTIONS" => self.route_handler.options(request, &mut self.context)?,
            "TRACE" => self.route_handler.trace(request, &mut self.context)?,
            "PUT" => self.route_handler.put(request, &mut self.context)?,
            "DELETE" => self.route_handler.delete(request, &mut self.context)?,
            "POST" => self.route_handler.post(request, &mut self.context)?,
            "PATCH" => self.route_handler.patch(request, &mut self.context)?,
            "CONNECT" => self.route_handler.connect(request, &mut self.context)?,
            met => return Err(http_err(501, format!("Unknown HTTP method: {met}"))),
        };

        stream
            .write_all(response.stringify()?.as_bytes())
            .map_err(|err| http_err(500, format!("Couldn't write to stream: {err}")))?;

        Ok(())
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

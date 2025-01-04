use context::Context;
use error::{http_err, HttpError};
use get::handle_get;
use post::handle_post;
use request::parse_request;
use response::Response;
use std::collections::HashMap;
use std::error::Error;
use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};

mod context;
mod error;
mod get;
mod post;
mod request;
mod response;

fn handle_incoming_connection(
    stream: &mut TcpStream,
    context: &mut Context,
) -> Result<(), HttpError> {
    let request = parse_request(stream)?;

    assert_eq!(request.http_version, "HTTP/1.1");

    println!("{} {}", request.method, request.path);

    let response = match request.method.as_str() {
        "GET" => handle_get(request, context)?,
        "POST" => handle_post(request, context)?,
        met => return Err(http_err(501, format!("Method {met} not implemented"))),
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

fn incoming_connection_wrapper<T: Error + 'static>(
    stream_result: Result<TcpStream, T>,
    context: &mut Context,
) -> Result<(), Box<dyn Error>> {
    let mut stream = stream_result?;
    if let Err(err) = handle_incoming_connection(&mut stream, context) {
        handle_http_error(&mut stream, err)?;
    }

    Ok(())
}

fn main() {
    let ip = SocketAddr::from(([127, 0, 0, 1], 8080));
    let listener = TcpListener::bind(ip).expect("Couldn't create listener");

    let mut context = Context::new();

    println!("Listening on {ip}");

    for stream in listener.incoming() {
        if let Err(err) = incoming_connection_wrapper(stream, &mut context) {
            eprintln!("Unrecoverable encountered: {err}. Abandoning connection");
        }
        println!("-----------------------");
    }
}

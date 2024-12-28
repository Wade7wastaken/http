use error::{http_err, HttpError};
use request::{parse_request, Request};
use response::Response;
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::io::Write;
use std::net::{TcpListener, TcpStream};

mod error;
mod request;
mod response;

fn handle_get(request: Request) -> Result<Response, HttpError> {
    println!("GET {}", request.path);

    let routes = HashMap::from([("/", "index.html"), ("/about", "about.html")]);

    let internal_file_name = routes
        .get(request.path.as_str())
        .ok_or(http_err(404, format!("Route not found: {}", request.path)))?;

    let contents = fs::read_to_string(internal_file_name).map_err(|err| {
        http_err(
            500,
            format!("File {internal_file_name} not found on server: {err}"),
        )
    })?;

    Ok(Response::new(
        "HTTP/1.1".into(),
        200,
        HashMap::new(),
        Some(contents),
    ))
}

fn handle_incoming_connection(stream: &mut TcpStream) -> Result<(), HttpError> {
    let request = parse_request(stream)?;

    assert_eq!(request.http_version, "HTTP/1.1");

    let response = match request.method.as_str() {
        "GET" => handle_get(request)?,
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
        Some(error.reason),
    )
    .stringify()?;

    stream.write_all(response.as_bytes())?;

    Ok(())
}

fn incoming_connection_wrapper<T: Error + 'static>(
    stream_result: Result<TcpStream, T>,
) -> Result<(), Box<dyn Error>> {
    let mut stream = stream_result?;
    if let Err(err) = handle_incoming_connection(&mut stream) {
        handle_http_error(&mut stream, err)?;
    }

    Ok(())
}

const IP: &str = "127.0.0.1:8080";

fn main() {
    let listener = TcpListener::bind(IP).expect("Couldn't create listener");

    println!("Listening on {IP}");

    for stream in listener.incoming() {
        if let Err(err) = incoming_connection_wrapper(stream) {
            eprintln!("Unrecoverable encountered: {err}. Abandoning connection");
        }
    }
}

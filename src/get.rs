use std::{collections::HashMap, fs};

use crate::{
    error::{http_err, HttpError},
    request::Request,
    response::Response,
};

pub fn handle_get(request: Request) -> Result<Response, HttpError> {
    println!("GET {}", request.path);

    let routes = HashMap::from([
        ("/", "pages/index.html"),
        ("/about", "pages/about.html"),
        ("/createUser", "pages/createUser.html"),
    ]);

    let internal_file_name = routes
        .get(request.path.as_str())
        .ok_or(http_err(404, include_str!("../pages/404.html").into()))?;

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

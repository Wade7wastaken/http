use std::collections::HashMap;

use crate::{
    error::{http_err, HttpError},
    request::Request,
    response::Response,
};

pub fn handle_post(request: Request) -> Result<Response, HttpError> {
    println!("POST {}", request.path);

    let response = match request.path.as_str() {
        "/add" => {
            println!("{:?}", request.body);

            Response::new("HTTP/1.1".into(), 204, HashMap::new(), None)
        }
        _ => return Err(http_err(404, include_str!("../pages/404.html").into())),
    };

    Ok(response)
}

use std::collections::HashMap;

use crate::{
    context::Context,
    error::{http_err, HttpError},
    request::Request,
    response::Response,
};

pub fn handle_get(request: Request, context: &mut Context) -> Result<Response, HttpError> {
    println!("GET {}", request.path);

    let contents = match request.path.as_str() {
        "/" => include_str!("../pages/index.html").replace("{{}}", &context.count.to_string()),
        _ => return Err(http_err(404, include_str!("../pages/404.html").into())),
    };

    Ok(Response::new(
        "HTTP/1.1".into(),
        200,
        HashMap::new(),
        Some(contents),
    ))
}

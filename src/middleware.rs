use crate::{
    error::Res,
    request::{Request, RequestMethod},
    response::Response,
    server::MiddlewareNext,
};

pub struct Middleware;

impl Middleware {
    pub fn head(mut request: Request, next: MiddlewareNext<'_>) -> Res<Response> {
        if request.method == RequestMethod::Head {
            request.method = RequestMethod::Get;
            let mut response = next(request)?;
            response.body = None;
            Ok(response)
        } else {
            next(request)
        }
    }
}

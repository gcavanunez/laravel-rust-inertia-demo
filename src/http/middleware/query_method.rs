use axum::body::Body;
use http::{Method, Request};
use tower::util::MapRequestLayer;

/// Marks a request that arrived with the `QUERY` method.
#[derive(Clone, Copy, Debug)]
pub struct QueryMethod;

/// Routes `QUERY` requests as `GET` requests.
///
/// The router only knows the standard methods, so this layer runs before routing. `QUERY` is safe
/// and repeatable like `GET`, but carries its data in the body, which handlers read as usual and
/// recognize through the [`QueryMethod`] extension.
pub fn route_query_as_get() -> MapRequestLayer<fn(Request<Body>) -> Request<Body>> {
    MapRequestLayer::new(mark_query_method)
}

fn mark_query_method(mut request: Request<Body>) -> Request<Body> {
    if request.method().as_str() == "QUERY" {
        *request.method_mut() = Method::GET;
        request.extensions_mut().insert(QueryMethod);
    }

    request
}

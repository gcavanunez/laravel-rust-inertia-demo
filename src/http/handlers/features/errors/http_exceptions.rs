use laravel::errors::Status as HttpStatus;
use laravel::prelude::*;
use serde::Deserialize;

/// The demo's server failure. `src/app.rs` renders it with the `ErrorPage` component even in
/// debug mode, where other server failures show the debug page.
#[derive(Debug, thiserror::Error, HttpStatus)]
#[error("Server Error")]
#[status(500)]
pub struct SimulatedServerError;

#[derive(Deserialize)]
pub enum Status {
    #[serde(rename = "403")]
    Forbidden,
    #[serde(rename = "404")]
    NotFound,
    #[serde(rename = "500")]
    ServerError,
    #[serde(rename = "unhandled")]
    Unhandled,
}

pub async fn show(Params(status): Params<Status>) -> laravel::Result<Response> {
    match status {
        Status::Forbidden => laravel::abort!(403, "Forbidden"),
        Status::NotFound => laravel::abort!(404, "Not Found"),
        Status::ServerError => Err(SimulatedServerError.into()),
        // A plain response rather than an error, so it skips the Inertia error page and the
        // client's httpException event handles it instead...
        Status::Unhandled => Ok((StatusCode::IM_A_TEAPOT, laravel::view::Html::raw(TEAPOT)).into_response()),
    }
}

const TEAPOT: &str = "<!DOCTYPE html><html><head><title>418 I'm a teapot</title></head>\
<body style=\"font-family: sans-serif; display: grid; place-items: center; min-height: 100vh; margin: 0\">\
<p>418 | I'm a teapot</p></body></html>";

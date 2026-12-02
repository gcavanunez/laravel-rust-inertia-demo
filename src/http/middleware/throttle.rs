use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Everyone shares the demo login, so visitors are counted by IP address rather than by user.
/// Partial reloads get their own, higher limit so the polling demos don't hit it.
#[middleware]
pub async fn throttle_requests(request: Request, next: Next) -> laravel::Result<Response> {
    let ip = request.ip();

    if request.header("x-inertia-partial-component").is_some() {
        return Throttle::per_minute(600)
            .bucket("partial")
            .by(ip.to_string())
            .handle(request, next)
            .await;
    }

    Throttle::per_minute(120)
        .bucket("global")
        .by(ip.to_string())
        .handle(request, next)
        .await
}

/// The live props demo broadcasts to every visitor, so keep each one from flooding the channel.
#[middleware]
pub async fn throttle_broadcasts(request: Request, next: Next) -> laravel::Result<Response> {
    let ip = request.ip();

    Throttle::per_minute(30)
        .bucket("broadcasts")
        .by(ip.to_string())
        .handle(request, next)
        .await
}

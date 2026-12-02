use laravel::prelude::*;

/// The version a fake deploy reports, which no browser has loaded.
pub const NEW_VERSION: &str = "new-asset-version-hash";

/// Fakes a deploy by reporting a newer asset version than the page has, which is what Inertia
/// sees when real assets change: a `409` location visit, with the new version in its headers.
pub async fn show(request: Request) -> Response {
    if request.header("x-inertia").is_none() {
        return Redirect::back().into_response();
    }

    (
        StatusCode::CONFLICT,
        [
            ("x-inertia-location", request.full_url()),
            ("x-inertia-version", NEW_VERSION.to_owned()),
        ],
    )
        .into_response()
}

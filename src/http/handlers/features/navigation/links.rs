use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::prelude::*;

use crate::support::clock;

pub async fn show() -> Page {
    inertia::render("Features/Navigation/Links", props! { timestamp => clock::date_time() })
}

pub async fn store(inertia: Inertia, request: Request) -> HttpResponse {
    let method = request.method().as_str().to_uppercase();

    inertia
        .flash("message", format!("{method} request received at {}", clock::time()))
        .back()
}

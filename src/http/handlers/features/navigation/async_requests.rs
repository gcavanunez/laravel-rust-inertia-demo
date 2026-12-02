use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;

use crate::support::clock;

pub async fn show(request: Request) -> Page {
    if request.header("x-inertia").is_some() {
        task::sleep(1.seconds()).await;
    }

    inertia::render(
        "Features/Navigation/AsyncRequests",
        props! { timestamp => clock::date_time() },
    )
}

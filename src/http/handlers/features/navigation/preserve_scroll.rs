use laravel::inertia::{self, Page, props};

use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/Navigation/PreserveScroll",
        props! { timestamp => clock::date_time() },
    )
}

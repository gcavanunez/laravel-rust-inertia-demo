pub mod back;
pub mod external;
pub mod to_route;

use laravel::inertia::{self, Page, props};

use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/Navigation/Redirects",
        props! { timestamp => clock::date_time() },
    )
}

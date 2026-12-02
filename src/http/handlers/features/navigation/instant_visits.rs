use laravel::inertia::{self, Page, props};

use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/Navigation/InstantVisits",
        props! {
            sourceTimestamp => clock::date_time(),
            message => "This is the source page.",
        },
    )
}

use laravel::inertia::{self, Page, props};

use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/Navigation/ManualVisits",
        props! {
            timestamp => clock::date_time(),
            counter => rand::random_range(1..=1000),
        },
    )
}

use laravel::inertia::{self, Page, props};

use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/Navigation/PreserveState",
        props! {
            serverCounter => rand::random_range(1..=1000),
            timestamp => clock::date_time(),
        },
    )
}

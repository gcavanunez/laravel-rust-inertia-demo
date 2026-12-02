use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::support::clock;

#[laravel::query]
pub struct Delay {
    #[default = 2]
    delay: i64,
}

pub async fn show(Query(Delay { delay }): Query<Delay>) -> Page {
    task::sleep(delay.clamp(0, 5).seconds()).await;

    inertia::render(
        "Features/Navigation/InstantVisitTarget",
        props! {
            greeting => "Hello from the server!",
            serverTimestamp => clock::date_time(),
            items => json!([
                { "id": 1, "name": "Server Item A" },
                { "id": 2, "name": "Server Item B" },
                { "id": 3, "name": "Server Item C" },
            ]),
        },
    )
}

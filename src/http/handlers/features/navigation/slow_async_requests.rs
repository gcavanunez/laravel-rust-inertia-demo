use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;

use crate::support::clock;

#[laravel::query]
pub struct Delay {
    #[default = 2]
    delay: i64,
}

pub async fn show(Query(Delay { delay }): Query<Delay>) -> Page {
    task::sleep(delay.clamp(0, 5).seconds()).await;

    inertia::render(
        "Features/Navigation/AsyncRequests",
        props! { timestamp => clock::date_time() },
    )
}

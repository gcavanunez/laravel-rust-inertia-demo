use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::support::clock;

#[laravel::query]
pub struct HistoryQuery {
    #[default]
    visit: i64,
}

pub async fn show(Query(query): Query<HistoryQuery>) -> Page {
    inertia::render(
        "Features/Navigation/HistoryManagement",
        props! {
            visit => query.visit,
            timestamp => clock::date_time(),
        },
    )
}

pub async fn store() -> Redirect {
    redirect!(show)
}

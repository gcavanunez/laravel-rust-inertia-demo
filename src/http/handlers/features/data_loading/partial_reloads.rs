use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::Contact;
use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/DataLoading/PartialReloads",
        props! {
            users => inertia::lazy(async || json!([
                { "id": 1, "name": "Alice", "role": "Admin" },
                { "id": 2, "name": "Bob", "role": "Editor" },
                { "id": 3, "name": "Charlie", "role": "Viewer" },
            ])),
            stats => inertia::lazy(async || Ok::<_, laravel::Error>(json!({
                "total": Contact::query().count().await?,
                "favorites": Contact::query().filter(Contact::is_favorited()).count().await?,
            }))),
            timestamp => inertia::lazy(async || clock::date_time()),
            randomNumber => inertia::lazy(async || rand::random_range(1..=1000)),
        },
    )
}

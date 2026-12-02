use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::support::clock;

pub async fn show(Params(page): Params<Option<u8>>) -> laravel::Result<Page> {
    let page = page.unwrap_or(1);

    laravel::abort_unless(matches!(page, 1 | 2), 404)?;

    Ok(inertia::render(
        "Features/DataLoading/OnceProps",
        props! {
            page,
            staticData => inertia::once(async || json!({
                "generatedAt": clock::date_time(),
                "randomId": rand::random_range(1000..=9999),
            })),
            freshData => inertia::once(async || json!({
                "generatedAt": clock::date_time(),
                "value": rand::random_range(1..=1000),
            }))
            .fresh(),
            expiringData => inertia::once(async || json!({
                "generatedAt": clock::date_time(),
                "value": rand::random_range(1..=1000),
            }))
            .until(5.seconds()),
            aliasedData => inertia::once(async || json!({
                "generatedAt": clock::date_time(),
                "value": rand::random_range(1..=1000),
            }))
            .once_as("shared-once-key"),
            dynamicData => json!({
                "timestamp": clock::date_time(),
                "randomNumber": rand::random_range(1..=1000),
            }),
        },
    ))
}

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use rand::seq::IndexedRandom;
use serde_json::json;

use crate::support::clock;

const POOL: [(i64, &str); 5] = [(1, "Alice"), (2, "Bob"), (3, "Charlie"), (4, "Diana"), (5, "Eve")];

const NOTIFICATION_TYPES: [&str; 10] = [
    "info", "success", "warning", "error", "alert", "update", "reminder", "system", "promo", "social",
];

const ACTIONS: [&str; 6] = ["created", "updated", "deleted", "restored", "archived", "published"];

const SUBJECTS: [&str; 6] = ["Contact", "Organization", "Note", "Invoice", "Report", "Task"];

pub async fn show(request: Request) -> laravel::Result<Page> {
    let count = next_contact_count(&request)?;
    let time = clock::time();

    let contacts: Vec<_> = POOL
        .iter()
        .take(count)
        .map(|(id, name)| json!({ "id": id, "name": name, "updated": time }))
        .collect();

    Ok(inertia::render(
        "Features/DataLoading/PropMerging",
        props! {
            notifications => inertia::merge(json!([{
                "id": rand::random_range(1000..=9999),
                "message": format!("Notification at {time}"),
                "type": pick(&NOTIFICATION_TYPES),
            }])),
            activities => inertia::merge(json!([{
                "id": rand::random_range(1000..=9999),
                "action": pick(&ACTIONS),
                "subject": pick(&SUBJECTS),
                "time": time,
            }]))
            .prepend(),
            contacts => inertia::merge(contacts).match_on("id"),
            timestamp => clock::date_time(),
        },
    ))
}

// Each partial reload reveals one more contact, until a reset starts the list over...
fn next_contact_count(request: &Request) -> laravel::Result<usize> {
    let session = request.session()?;

    let resetting = request
        .header("x-inertia-reset")
        .is_some_and(|reset| reset.split(',').any(|prop| prop == "contacts"));

    let count = if !resetting && request.header("x-inertia-partial-data").is_some() {
        (session.get::<usize>("prop_merging_count").unwrap_or(1) + 1).min(POOL.len())
    } else {
        1
    };

    session.put("prop_merging_count", count);

    Ok(count)
}

fn pick(choices: &[&'static str]) -> &'static str {
    choices.choose(&mut rand::rng()).copied().unwrap_or_default()
}

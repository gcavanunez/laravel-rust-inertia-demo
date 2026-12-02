use laravel::inertia::{self, Page, props};
use rand::Rng;
use rand::seq::IndexedRandom;
use serde_json::json;

use crate::support::clock;

const WORDS: [&str; 24] = [
    "lorem",
    "ipsum",
    "dolor",
    "sit",
    "amet",
    "consectetur",
    "adipiscing",
    "elit",
    "sed",
    "do",
    "eiusmod",
    "tempor",
    "incididunt",
    "ut",
    "labore",
    "et",
    "dolore",
    "magna",
    "aliqua",
    "enim",
    "minim",
    "veniam",
    "quis",
    "nostrud",
];

pub async fn show() -> Page {
    let items: Vec<_> = (1..=50)
        .map(|id| json!({ "id": id, "title": format!("Item #{id}"), "description": sentence() }))
        .collect();

    inertia::render(
        "Features/Navigation/ScrollManagement",
        props! {
            timestamp => clock::date_time(),
            items,
        },
    )
}

fn sentence() -> String {
    let mut rng = rand::rng();
    let length = rng.random_range(6..=12);

    let words: Vec<&str> = (0..length).filter_map(|_| WORDS.choose(&mut rng).copied()).collect();
    let sentence = words.join(" ");

    let mut chars = sentence.chars();

    match chars.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

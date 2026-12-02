use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;

use crate::models::Contact;
use crate::support::clock;

pub async fn show() -> laravel::Result<Page> {
    let contact_count = Contact::query().count().await?;

    Ok(inertia::render(
        "Features/DataLoading/Polling",
        props! {
            currentTime => clock::date_time(),
            // Partial reloads that only ask for the current time skip the delay...
            randomNumber => inertia::lazy(async || {
                task::sleep(rand::random_range(500..=3000).milliseconds()).await;

                rand::random_range(1..=1000)
            }),
            contactCount => contact_count,
        },
    ))
}

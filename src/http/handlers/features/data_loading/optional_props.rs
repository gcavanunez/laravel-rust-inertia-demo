use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use super::summaries;
use crate::models::Contact;
use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/DataLoading/OptionalProps",
        props! {
            regularData => json!({
                "timestamp": clock::date_time(),
                "message": "This prop is always included in the response.",
            }),
            optionalData => inertia::optional(async || {
                task::sleep(500.milliseconds()).await;

                let contacts = Contact::query().order_by(Contact::id).limit(3).get().await?;

                Ok::<_, laravel::Error>(json!({
                    "generatedAt": clock::date_time(),
                    "contacts": summaries(&contacts),
                }))
            }),
            deferredData => inertia::defer(async || {
                task::sleep(600.milliseconds()).await;

                Ok::<_, laravel::Error>(json!({
                    "generatedAt": clock::date_time(),
                    "totalContacts": Contact::query().count().await?,
                }))
            }),
        },
    )
}

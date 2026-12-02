use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use super::summaries;
use crate::models::Contact;
use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/DataLoading/WhenVisible",
        props! {
            section1 => inertia::optional(async || {
                task::sleep(500.milliseconds()).await;

                let contacts = Contact::query().order_by(Contact::id).limit(3).get().await?;

                Ok::<_, laravel::Error>(summaries(&contacts))
            }),
            section2 => inertia::optional(async || {
                task::sleep(800.milliseconds()).await;

                Ok::<_, laravel::Error>(json!({
                    "totalContacts": Contact::query().count().await?,
                    "generated": clock::date_time(),
                }))
            }),
            section3 => inertia::optional(async || {
                task::sleep(600.milliseconds()).await;

                let favorites = Contact::query()
                    .filter(Contact::is_favorited())
                    .order_by(Contact::id)
                    .limit(5)
                    .get()
                    .await?;

                Ok::<_, laravel::Error>(summaries(&favorites))
            }),
        },
    )
}

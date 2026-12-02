use laravel::errors::Status;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use super::summaries;
use crate::models::Contact;

/// An expected failure of the flaky report, which the page recovers from without logging it.
#[derive(Debug, thiserror::Error, Status)]
#[error("Upstream report service is unavailable.")]
#[status(503)]
pub struct FlakyReport;

pub async fn show(request: Request) -> Page {
    let force_success = request.header("x-force-success").is_some();

    inertia::render(
        "Features/DataLoading/DeferredProps",
        props! {
            quickStat => "Loaded instantly",
            slowStats => inertia::defer(async || {
                task::sleep(800.milliseconds()).await;

                Ok::<_, laravel::Error>(json!({
                    "totalContacts": Contact::query().count().await?,
                    "totalFavorites": Contact::query().filter(Contact::is_favorited()).count().await?,
                }))
            }),
            heavyData => inertia::defer(async || {
                task::sleep(1500.milliseconds()).await;

                let contacts = Contact::query()
                    .latest(Contact::created_at)
                    .order_by(Contact::id.desc())
                    .limit(5)
                    .get()
                    .await?;

                Ok::<_, laravel::Error>(summaries(&contacts))
            })
            .group("heavy"),
            flakyReport => inertia::defer(async move || {
                task::sleep(600.milliseconds()).await;

                if !force_success {
                    return Err(laravel::Error::from(FlakyReport));
                }

                Ok(json!({ "value": rand::random_range(1000..=9999) }))
            })
            .rescue(),
        },
    )
}

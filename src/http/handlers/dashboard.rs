use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Dates;

use crate::models::{Contact, Note, Organization};

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let recent_activity = Note::query()
        .with((Note::contact, Note::user))
        .latest(Note::created_at)
        .order_by(Note::id.desc())
        .limit(10)
        .get()
        .await?;

    Ok(inertia::render(
        "Crm/Dashboard",
        props! {
            totalContacts => inertia::defer(async || Contact::query().count().await),
            totalOrganizations => inertia::defer(async || Organization::query().count().await),
            recentNotesCount => inertia::defer(async || {
                let week_ago = laravel::now().minus(7.days()).timestamp();

                Note::query().filter(Note::created_at.ge(week_ago)).count().await
            }),
            recentActivity => recent_activity,
        },
    ))
}

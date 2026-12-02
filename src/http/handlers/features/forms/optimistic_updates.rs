use laravel::inertia::{self, Page, props};

use crate::models::Contact;

pub async fn show() -> laravel::Result<Page> {
    let contacts = Contact::query()
        .latest(Contact::created_at)
        .order_by(Contact::id.desc())
        .limit(10)
        .get()
        .await?;

    Ok(inertia::render("Features/Forms/OptimisticUpdates", props! { contacts }))
}

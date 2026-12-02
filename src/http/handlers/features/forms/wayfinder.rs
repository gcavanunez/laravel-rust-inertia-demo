use laravel::inertia::{self, Page, props};

use crate::models::Contact;

pub async fn show() -> laravel::Result<Page> {
    let sample_contact = Contact::query().order_by(Contact::id).first_or_fail().await?;

    Ok(inertia::render(
        "Features/Forms/Wayfinder",
        props! { sampleContact => sample_contact },
    ))
}

use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Contact, Note, User};

#[laravel::input(fills = Note)]
#[validate(authenticated)]
pub struct NoteForm {
    #[validate(required)]
    pub body: String,
}

pub async fn store(
    contact: Contact,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(input): Valid<NoteForm>,
) -> laravel::Result<HttpResponse> {
    create!(contact.notes() { user: &user, ..input }).await?;

    Ok(inertia.flash("message", "Note added.").back())
}

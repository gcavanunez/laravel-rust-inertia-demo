use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;

use crate::models::Contact;

pub async fn store(mut contact: Contact, inertia: Inertia) -> laravel::Result<HttpResponse> {
    update!(contact {
        is_favorite: !contact.is_favorite
    })
    .await?;

    let message = if contact.is_favorite {
        "Added to favorites."
    } else {
        "Removed from favorites."
    };

    Ok(inertia.flash("message", message).back())
}

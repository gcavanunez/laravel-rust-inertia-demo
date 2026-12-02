use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;
use laravel::prelude::*;
use laravel::task;
use laravel::validation::invalid;

use crate::models::Contact;

#[laravel::input]
#[validate(authenticated)]
pub struct Toggle {
    #[serde(default)]
    pub simulate_error: bool,
}

pub async fn store(
    mut contact: Contact,
    inertia: Inertia,
    Valid(toggle): Valid<Toggle>,
) -> laravel::Result<HttpResponse> {
    task::sleep(1.seconds()).await;

    if toggle.simulate_error {
        invalid!(contact => "Simulated validation error for optimistic update rollback demo.");
    }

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

use laravel::inertia::{HttpResponse, Inertia};

use super::ProfileForm;
use crate::http::precognition::Precognitive;

pub async fn store(inertia: Inertia, Precognitive(form): Precognitive<ProfileForm>) -> HttpResponse {
    inertia
        .flash("message", format!("Form submitted successfully! Name: {}", form.name))
        .back()
}

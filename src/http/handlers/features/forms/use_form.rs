use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

use super::ProfileForm;

pub async fn store(inertia: Inertia, Valid(form): Valid<ProfileForm>) -> HttpResponse {
    inertia
        .flash("message", format!("Form submitted successfully! Name: {}", form.name))
        .back()
}

use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

#[laravel::input]
#[validate(authenticated, form = "secondaryForm")]
pub struct Post {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, min_length(10))]
    pub body: String,
}

pub async fn store(inertia: Inertia, Valid(_post): Valid<Post>) -> HttpResponse {
    inertia
        .flash("message", "Secondary form submitted successfully!")
        .back()
}

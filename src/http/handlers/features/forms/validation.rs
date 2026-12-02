use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

#[laravel::input]
#[validate(authenticated)]
pub struct Signup {
    #[validate(required.message("Please enter your full name."), max_length(255))]
    pub name: String,
    #[validate(
        required.message("We need your email address."),
        email.message("That doesn't look like a valid email."),
        max_length(255),
    )]
    pub email: String,
    #[validate(
        required.message("Please enter your age."),
        min_value(18).message("You must be at least 18 years old."),
        max_value(120).message("Please enter a valid age."),
        invalid = "Please enter your age as a whole number.",
    )]
    pub age: u32,
    #[validate(
        url.message("Please enter a valid URL (e.g., https://example.com)."),
        max_length(255),
    )]
    pub website: Option<String>,
}

pub async fn store(inertia: Inertia, Valid(_signup): Valid<Signup>) -> HttpResponse {
    inertia.flash("message", "Primary form submitted successfully!").back()
}

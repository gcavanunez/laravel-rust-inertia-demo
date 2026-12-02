use laravel::inertia::{HttpResponse, Inertia};

use crate::http::precognition::Precognitive;

#[laravel::input]
#[validate(authenticated)]
pub struct Account {
    #[validate(required, min_length(3), max_length(20), alpha_dash)]
    pub username: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: String,
    #[validate(required, same(password))]
    pub password_confirmation: String,
}

pub async fn store(inertia: Inertia, Precognitive(account): Precognitive<Account>) -> HttpResponse {
    inertia
        .flash("message", format!("Account created for {}!", account.username))
        .back()
}

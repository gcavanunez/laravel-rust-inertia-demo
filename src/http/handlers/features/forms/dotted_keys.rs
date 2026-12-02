use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;
use serde::Serialize;

#[laravel::input]
#[derive(Serialize)]
#[validate(authenticated)]
pub struct Registration {
    pub user: Person,
    pub address: Address,
    #[serde(default)]
    #[validate(each(max_length(50)))]
    pub tags: Vec<Option<String>>,
}

#[laravel::input]
#[derive(Serialize)]
pub struct Person {
    #[validate(required, max_length(255), label = "name")]
    pub name: String,
    #[validate(required, email, max_length(255), label = "email")]
    pub email: String,
}

#[laravel::input]
#[derive(Serialize)]
pub struct Address {
    #[validate(required, max_length(255), label = "street")]
    pub street: String,
    #[validate(required, max_length(255), label = "city")]
    pub city: String,
}

pub async fn store(inertia: Inertia, Valid(registration): Valid<Registration>) -> HttpResponse {
    inertia
        .flash("message", "Form submitted successfully!")
        .flash("parsedData", &registration)
        .back()
}

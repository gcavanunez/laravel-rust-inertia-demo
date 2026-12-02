pub mod error;
pub mod warning;

use laravel::inertia::{HttpResponse, Inertia};

pub async fn store(inertia: Inertia) -> HttpResponse {
    inertia
        .flash("message", "This is a flash message from the server!")
        .flash("type", "success")
        .back()
}

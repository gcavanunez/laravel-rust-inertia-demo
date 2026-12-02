use laravel::inertia::{HttpResponse, Inertia};

pub async fn store(inertia: Inertia) -> HttpResponse {
    inertia
        .flash("message", "Something went wrong!")
        .flash("type", "error")
        .back()
}

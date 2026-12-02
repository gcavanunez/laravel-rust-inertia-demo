use laravel::inertia::{HttpResponse, Inertia};

pub async fn store(inertia: Inertia) -> HttpResponse {
    inertia
        .flash("message", "Please check your input.")
        .flash("type", "warning")
        .back()
}

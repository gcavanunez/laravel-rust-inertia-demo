use laravel::inertia::{HttpResponse, Inertia};

pub async fn store(inertia: Inertia) -> HttpResponse {
    inertia.flash("message", "Visit callback action completed!").back()
}

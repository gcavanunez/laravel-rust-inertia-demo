use laravel::inertia::{HttpResponse, Inertia};

pub async fn store(inertia: Inertia) -> HttpResponse {
    inertia.flash("message", "Redirected back via Redirect::back()").back()
}

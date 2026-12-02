use laravel::inertia::{self, HttpResponse};

pub async fn store() -> laravel::Result<HttpResponse> {
    inertia::location("https://cloud.laravel.com")
}

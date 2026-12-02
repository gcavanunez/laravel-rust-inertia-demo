use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::task;

pub async fn show() -> Page {
    task::sleep(2.seconds()).await;

    inertia::render("Features/Events/Progress", ())
}

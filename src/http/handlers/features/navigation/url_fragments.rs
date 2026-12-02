pub mod preserve_redirect;
pub mod preserve_target;
pub mod redirect_hash;

use laravel::inertia::{self, Page, props};

use crate::support::clock;

pub async fn show() -> Page {
    inertia::render(
        "Features/Navigation/UrlFragments",
        props! { timestamp => clock::date_time() },
    )
}

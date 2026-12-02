use laravel::inertia;
use laravel::prelude::*;

use super::preserve_target;

pub async fn show() -> laravel::Result<Redirect> {
    inertia::preserve_fragment()?;

    Ok(redirect!(preserve_target::show))
}

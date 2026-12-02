use laravel::inertia;
use laravel::prelude::*;

use super::show;

pub async fn store() -> laravel::Result<Redirect> {
    inertia::flash("message", "Redirected via redirect!()")?;

    Ok(redirect!(show))
}

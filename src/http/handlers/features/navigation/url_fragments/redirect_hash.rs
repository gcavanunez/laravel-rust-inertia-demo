use laravel::prelude::*;

use super::show as url_fragments;

pub async fn show() -> laravel::Result<Redirect> {
    Ok(Redirect::to(format!("{}#server-section", route!(url_fragments)?)))
}

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::Contact;

#[laravel::query]
pub struct ScrollFilters {
    #[default]
    favorites: bool,
}

pub async fn show(Query(ScrollFilters { favorites }): Query<ScrollFilters>) -> Page {
    inertia::render(
        "Features/DataLoading/InfiniteScroll",
        props! {
            contacts => inertia::scroll_with(async move || {
                Contact::query()
                    .when(favorites, |query| query.filter(Contact::is_favorited()))
                    .order_by(Contact::created_at.desc())
                    .order_by(Contact::id.desc())
                    .cursor_paginate(10)
                    .await
            }),
        },
    )
}

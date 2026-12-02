use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Contact, Organization};

#[laravel::query]
#[derive(Serialize)]
pub struct OrganizationFilters {
    #[default]
    search: String,
}

#[laravel::input(fills = Organization)]
#[validate(authenticated)]
pub struct OrganizationForm {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn index(Query(filters): Query<OrganizationFilters>) -> laravel::Result<Page> {
    let organizations = Organization::query()
        .with_count(Organization::contacts)
        .when(!filters.search.is_empty(), |query| {
            query.filter(Organization::matching(&filters.search))
        })
        .order_by(Organization::name)
        .paginate(20)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "Organizations/Index",
        props! { organizations, filters },
    ))
}

pub async fn show(mut organization: Organization) -> laravel::Result<Page> {
    organization.load_count(Organization::contacts).await?;

    let organization_id = organization.id;

    Ok(inertia::render(
        "Organizations/Show",
        props! {
            organization,
            contacts => inertia::scroll_with(async move || {
                Contact::query()
                    .filter(Contact::organization_id.eq(organization_id))
                    .order_by(Contact::first_name)
                    .order_by(Contact::last_name)
                    .order_by(Contact::id)
                    .cursor_paginate(15)
                    .await
            }),
        },
    ))
}

pub async fn update(
    mut organization: Organization,
    inertia: Inertia,
    Valid(input): Valid<OrganizationForm>,
) -> laravel::Result<HttpResponse> {
    update!(organization { ..input }).await?;

    Ok(inertia.flash("message", "Organization updated.").back())
}

use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Dates;
use serde::Serialize;
use serde_json::json;

use crate::config::demo::Demo;
use crate::http::middleware::QueryMethod;
use crate::models::{Contact, Organization};

#[laravel::input]
#[derive(Clone, Default, Serialize)]
pub struct Filters {
    #[serde(default)]
    search: Option<String>,
    #[serde(default)]
    organizations: Vec<i64>,
    #[serde(default)]
    favorites: bool,
}

pub async fn show(request: Request) -> laravel::Result<Page> {
    laravel::abort_unless(laravel::config().section::<Demo>().query_method, 404)?;

    let querying = request.extension::<QueryMethod>().is_some();
    let filters: Filters = if querying { request.parse()? } else { Filters::default() };

    let method = if querying { "QUERY" } else { "GET" };
    let body = request
        .content()
        .filter(|body| !body.is_empty())
        .map(|body| String::from_utf8_lossy(body).into_owned());

    let organizations: Vec<_> = Organization::query()
        .order_by(Organization::name)
        .get()
        .await?
        .into_iter()
        .map(|organization| json!({ "id": organization.id, "name": organization.name }))
        .collect();

    let (for_contacts, for_matches) = (filters.clone(), filters.clone());

    Ok(inertia::render(
        "Features/Navigation/QueryVisits",
        props! {
            filters => json!({
                "search": filters.search.clone().unwrap_or_default(),
                "organizations": filters.organizations,
                "favorites": filters.favorites,
            }),
            organizations,
            contacts => inertia::lazy(async move || {
                let contacts = matching(&for_contacts)
                    .with(Contact::organization)
                    .order_by(Contact::last_name)
                    .limit(8)
                    .get()
                    .await?;

                Ok::<_, laravel::Error>(contacts.iter().map(|contact| json!({
                    "id": contact.id,
                    "name": contact.name(),
                    "organization": contact.organization.as_ref().map(|organization| &organization.name),
                    "isFavorite": contact.is_favorite,
                })).collect::<Vec<_>>())
            }),
            matches => inertia::defer(async move || matching(&for_matches).count().await),
            lastRequest => inertia::lazy(async move || json!({
                "method": method,
                "body": body,
                "at": laravel::now().format("%H:%M:%S%.3f").to_string(),
            })),
        },
    ))
}

fn matching(filters: &Filters) -> Builder<Contact> {
    let search = filters.search.clone().unwrap_or_default();

    Contact::query()
        .when(!search.is_empty(), |query| query.filter(Contact::matching(&search)))
        .when(!filters.organizations.is_empty(), |query| {
            query.filter(Contact::organization_id.is_in(filters.organizations.clone()))
        })
        .when(filters.favorites, |query| query.filter(Contact::is_favorited()))
}

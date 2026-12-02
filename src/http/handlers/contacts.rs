pub mod favorite;
pub mod notes;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Contact, Note, Organization};

#[laravel::query]
#[derive(Serialize)]
pub struct ContactFilters {
    #[default]
    search: String,
    #[default]
    favorite: bool,
}

#[laravel::input(fills = Contact)]
#[validate(authenticated)]
pub struct ContactForm {
    #[validate(required, max_length(255))]
    pub first_name: String,
    #[validate(required, max_length(255))]
    pub last_name: String,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(255))]
    pub phone: Option<String>,
    #[validate(exists(Organization::id))]
    pub organization_id: Option<i64>,
}

pub async fn index(Query(filters): Query<ContactFilters>) -> Page {
    let ContactFilters { search, favorite } = &filters;
    let (search, favorite) = (search.clone(), *favorite);

    inertia::render(
        "Contacts/Index",
        props! {
            contacts => inertia::scroll_with(async move || {
                Contact::query()
                    .with(Contact::organization)
                    .when(!search.is_empty(), |query| query.filter(Contact::matching(&search)))
                    .when(favorite, |query| query.filter(Contact::is_favorited()))
                    .order_by(Contact::first_name)
                    .order_by(Contact::last_name)
                    .order_by(Contact::id)
                    .cursor_paginate(15)
                    .await
            }),
            filters,
        },
    )
}

pub async fn create() -> laravel::Result<Page> {
    let organizations = Organization::query().order_by(Organization::name).get().await?;

    Ok(inertia::render("Contacts/Create", props! { organizations }))
}

pub async fn store(Valid(input): Valid<ContactForm>) -> laravel::Result<Redirect> {
    let contact = create!(Contact { ..input }).await?;

    inertia::flash("message", "Contact created.")?;

    Ok(redirect!(show, &contact))
}

pub async fn show(mut contact: Contact) -> laravel::Result<Page> {
    contact.load(Contact::organization).await?;

    let contact_id = contact.id;

    Ok(inertia::render(
        "Contacts/Show",
        props! {
            contact,
            notes => inertia::defer(async move || {
                Note::query()
                    .filter(Note::contact_id.eq(contact_id))
                    .with(Note::user)
                    .latest(Note::created_at)
                    .order_by(Note::id.desc())
                    .get()
                    .await
            }),
        },
    ))
}

pub async fn edit(mut contact: Contact) -> laravel::Result<Page> {
    contact.load(Contact::organization).await?;

    let organizations = Organization::query().order_by(Organization::name).get().await?;

    Ok(inertia::render("Contacts/Edit", props! { contact, organizations }))
}

pub async fn update(mut contact: Contact, Valid(input): Valid<ContactForm>) -> laravel::Result<Redirect> {
    update!(contact { ..input }).await?;

    inertia::flash("message", "Contact updated.")?;

    Ok(redirect!(show, &contact))
}

pub async fn destroy(contact: Contact) -> laravel::Result<Redirect> {
    contact.delete().await?;

    inertia::flash("message", "Contact deleted.")?;

    Ok(redirect!(index))
}

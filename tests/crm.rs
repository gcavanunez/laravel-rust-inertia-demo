use app::models::{Contact, Note, Organization, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_defers_its_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    Note::factory().count(3).for_(Note::user, &user).create().await?;

    let page = app
        .get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia();

    page.component("Crm/Dashboard")
        .has_count("recentActivity", 3)
        .has("recentActivity.0.contact.first_name")
        .equals("recentActivity.0.user.email", user.email.as_str())
        .missing("totalContacts")
        .deferred("default", &["totalContacts", "totalOrganizations", "recentNotesCount"]);

    page.load_deferred_props()
        .await
        .equals("totalContacts", 3)
        .equals("totalOrganizations", 3)
        .equals("recentNotesCount", 3);

    Ok(())
}

#[laravel::test]
async fn contacts_can_be_filtered(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    create!(Contact::factory() { first_name: "Ada", last_name: "Lovelace", is_favorite: true }).await?;
    create!(Contact::factory() { first_name: "Grace", last_name: "Hopper", is_favorite: false }).await?;

    app.get("/contacts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Contacts/Index")
        .has_count("contacts.data", 2)
        .equals("contacts.data.0.first_name", "Ada")
        .has("contacts.data.0.organization.name")
        .equals("filters", json!({ "search": "", "favorite": false }));

    app.get("/contacts?favorite=1")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("contacts.data", 1)
        .equals("contacts.data.0.first_name", "Ada");

    app.get("/contacts?search=hop")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("contacts.data", 1)
        .equals("contacts.data.0.first_name", "Grace")
        .equals("filters.search", "hop");

    Ok(())
}

#[laravel::test]
async fn contacts_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    let organization_id = organization.id.to_string();

    app.post("/contacts")
        .acting_as(&user)
        .form([
            ("first_name", "Ada"),
            ("last_name", "Lovelace"),
            ("email", "ada@example.com"),
            ("phone", ""),
            ("organization_id", organization_id.as_str()),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Contacts/Show")
        .equals("contact.first_name", "Ada")
        .equals("contact.organization.id", organization.id)
        .flash("message", "Contact created.");

    let contact = Contact::query()
        .filter(Contact::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(contact.phone, None);
    assert_eq!(contact.organization_id, Some(organization.id));

    Ok(())
}

#[laravel::test]
async fn contacts_are_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/contacts")
        .acting_as(&user)
        .from("/contacts/create")
        .form([
            ("first_name", ""),
            ("last_name", ""),
            ("email", "not-an-email"),
            ("organization_id", "999999"),
        ])
        .await
        .assert_redirect_back_with_errors(&["first_name", "last_name", "email", "organization_id"]);

    Ok(())
}

#[laravel::test]
async fn contacts_defer_their_notes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let contact = Contact::factory().create().await?;

    Note::factory()
        .count(2)
        .for_(Note::user, &user)
        .for_(Note::contact, &contact)
        .create()
        .await?;

    let page = app
        .get(format!("/contacts/{}", contact.id))
        .acting_as(&user)
        .await
        .assert_inertia();

    page.component("Contacts/Show")
        .equals("contact.id", contact.id)
        .missing("notes")
        .deferred("default", &["notes"]);

    page.load_deferred_props()
        .await
        .has_count("notes", 2)
        .equals("notes.0.user.email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn contacts_can_be_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let contact = Contact::factory().without_organization().create().await?;
    let path = format!("/contacts/{}", contact.id);

    app.get(format!("{path}/edit"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Contacts/Edit")
        .equals("contact.organization", serde_json::Value::Null);

    app.put(&path)
        .acting_as(&user)
        .form([("first_name", "Augusta"), ("last_name", "King")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("contact.first_name", "Augusta")
        .flash("message", "Contact updated.");

    app.delete(&path)
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Contacts/Index")
        .flash("message", "Contact deleted.");

    assert!(Contact::find(contact.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn contacts_can_be_favorited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let contact = create!(Contact::factory() { is_favorite: false }).await?;
    let path = format!("/contacts/{}", contact.id);

    app.post(format!("{path}/favorite"))
        .acting_as(&user)
        .from(&path)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("contact.is_favorite", true)
        .flash("message", "Added to favorites.");

    app.post(format!("{path}/favorite"))
        .acting_as(&user)
        .from(&path)
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("contact.is_favorite", false)
        .flash("message", "Removed from favorites.");

    Ok(())
}

#[laravel::test]
async fn notes_are_written_by_the_signed_in_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let contact = Contact::factory().create().await?;
    let path = format!("/contacts/{}", contact.id);

    app.post(format!("{path}/notes"))
        .acting_as(&user)
        .from(&path)
        .form([("body", "Met at the conference.")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("message", "Note added.");

    let note = Note::query()
        .filter(Note::contact_id.eq(contact.id))
        .first_or_fail()
        .await?;

    assert_eq!(note.user_id, user.id);
    assert_eq!(note.body, "Met at the conference.");

    app.post(format!("{path}/notes"))
        .acting_as(&user)
        .from(&path)
        .form([("body", "")])
        .await
        .assert_redirect_back_with_errors(&["body"]);

    Ok(())
}

#[laravel::test]
async fn organizations_are_paginated_with_their_contact_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let acme = create!(Organization::factory() { name: "Acme" }).await?;

    create!(Organization::factory() { name: "Globex" }).await?;
    Contact::factory()
        .count(2)
        .for_(Contact::organization, &acme)
        .create()
        .await?;

    app.get("/organizations")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Organizations/Index")
        .has_count("organizations.data", 2)
        .equals("organizations.data.0.name", "Acme")
        .equals("organizations.data.0.contacts_count", 2)
        .equals("organizations.total", 2);

    app.get("/organizations?search=glob")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("organizations.data", 1)
        .equals("organizations.data.0.name", "Globex");

    app.get(format!("/organizations/{}", acme.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Organizations/Show")
        .equals("organization.contacts_count", 2)
        .has_count("contacts.data", 2);

    Ok(())
}

#[laravel::test]
async fn organizations_can_be_renamed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    let path = format!("/organizations/{}", organization.id);

    app.put(&path)
        .acting_as(&user)
        .from(&path)
        .form([("name", "Renamed Inc")])
        .follow_redirects()
        .await
        .assert_inertia()
        .equals("organization.name", "Renamed Inc")
        .flash("message", "Organization updated.");

    app.put(&path)
        .acting_as(&user)
        .from(&path)
        .form([("name", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

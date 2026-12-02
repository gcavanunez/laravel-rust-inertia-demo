use app::models::{Contact, Organization, User};
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;

fn query() -> Method {
    Method::from_bytes(b"QUERY").expect("QUERY is a valid method")
}

async fn current_version(app: &Application, user: &User) -> String {
    let page = app.get("/dashboard").acting_as(user).await.assert_inertia();

    page.page().version.clone()
}

#[laravel::test]
async fn links_accept_every_method(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
        let expected = format!("{method} request received at");

        let page = app
            .request(method, "/features/navigation/links")
            .acting_as(&user)
            .from("/features/navigation/links")
            .follow_redirects()
            .await
            .assert_inertia();

        page.component("Features/Navigation/Links");

        let message = page.page().flash["message"].as_str().unwrap_or_default();

        assert!(message.starts_with(&expected), "{message}");
    }

    Ok(())
}

#[laravel::test]
async fn links_render_for_query_visits(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.request(query(), "/features/navigation/links")
        .acting_as(&user)
        .json(json!({ "search": "Inertia" }))
        .await
        .assert_ok()
        .assert_inertia()
        .component("Features/Navigation/Links");

    Ok(())
}

#[laravel::test]
async fn query_visits_filter_with_the_request_body(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let acme = create!(Organization::factory() { name: "Acme" }).await?;
    let globex = create!(Organization::factory() { name: "Globex" }).await?;

    create!(Contact::factory() { first_name: "John", last_name: "Doe", is_favorite: true, organization: &acme })
        .await?;
    create!(Contact::factory() { first_name: "Jane", last_name: "Roe", is_favorite: false, organization: &acme })
        .await?;
    create!(Contact::factory() { first_name: "Jack", last_name: "Smith", is_favorite: false, organization: &globex })
        .await?;

    app.get("/features/navigation/query-visits")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Features/Navigation/QueryVisits")
        .equals("lastRequest.method", "GET")
        .equals("lastRequest.body", serde_json::Value::Null)
        .has_count("contacts", 3)
        .has_count("organizations", 2);

    app.request(query(), "/features/navigation/query-visits")
        .acting_as(&user)
        .json(json!({ "organizations": [acme.id], "favorites": true }))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.organizations", json!([acme.id]))
        .equals("filters.favorites", true)
        .equals("lastRequest.method", "QUERY")
        .has_count("contacts", 1)
        .equals("contacts.0.name", "John Doe")
        .equals("contacts.0.organization", "Acme");

    let version = current_version(&app, &user).await;

    app.request(query(), "/features/navigation/query-visits")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .header("x-inertia-partial-component", "Features/Navigation/QueryVisits")
        .header("x-inertia-partial-data", "contacts,matches")
        .json(json!({ "search": "Jane" }))
        .await
        .assert_ok()
        .assert_json_count_at("props.contacts", 1)
        .assert_json_path("props.contacts.0.name", "Jane Roe")
        .assert_json_path("props.matches", 1)
        .assert_json_missing_path("props.organizations");

    Ok(())
}

fn app_without_query_method() -> Application {
    app::testing::configure()
        .with_env("DEMO_QUERY_METHOD", "false")
        .create()
}

#[laravel::test(app = app_without_query_method)]
async fn query_demos_can_be_hidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/features/navigation/links")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("queryMethod", false);

    app.get("/features/navigation/query-visits")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn redirects_flash_where_they_land(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/navigation/redirects/back")
        .acting_as(&user)
        .from("/features/navigation/redirects")
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("message", "Redirected back via Redirect::back()");

    app.post("/features/navigation/redirects/to-route")
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Features/Navigation/Redirects")
        .flash("message", "Redirected via redirect!()");

    app.post("/features/navigation/history-management")
        .acting_as(&user)
        .await
        .assert_redirect_contains("/features/navigation/history-management");

    Ok(())
}

#[laravel::test]
async fn external_and_fragment_redirects_become_conflicts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let version = current_version(&app, &user).await;

    app.post("/features/navigation/redirects/external")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "https://cloud.laravel.com");

    app.post("/features/navigation/url-fragments/redirect-hash")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await
        .assert_status(409)
        .assert_header_contains(
            "x-inertia-redirect",
            "/features/navigation/url-fragments#server-section",
        );

    Ok(())
}

#[laravel::test]
async fn preserved_fragments_reach_the_target_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .get("/features/navigation/url-fragments/preserve-redirect")
        .acting_as(&user)
        .follow_redirects()
        .await
        .assert_inertia();

    page.component("Features/Navigation/UrlFragments")
        .equals("redirectedFrom", "preserveFragment redirect");

    assert!(page.page().preserve_fragment);

    Ok(())
}

#[laravel::test]
async fn history_management_reads_the_visit_number(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/features/navigation/history-management?visit=3")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("visit", 3);

    app.get("/features/navigation/scroll-management")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("items", 50)
        .equals("items.49.title", "Item #50");

    Ok(())
}

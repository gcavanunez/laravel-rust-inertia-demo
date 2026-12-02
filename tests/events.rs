use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn event_actions_flash_a_message(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (path, message) in [
        ("/features/events/global-events", "Action completed successfully!"),
        ("/features/events/once-events", "One-shot action fired!"),
        ("/features/events/visit-callbacks", "Visit callback action completed!"),
    ] {
        app.post(format!("{path}/action"))
            .acting_as(&user)
            .from(path)
            .follow_redirects()
            .await
            .assert_inertia()
            .flash("message", message);
    }

    Ok(())
}

#[laravel::test]
async fn a_fake_deploy_reports_a_new_asset_version(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let page = app
        .get("/features/events/location-event")
        .acting_as(&user)
        .await
        .assert_inertia();
    let version = page.page().version.clone();

    app.get("/features/events/location-event/deploy")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await
        .assert_status(409)
        .assert_header_contains("x-inertia-location", "/features/events/location-event/deploy")
        .assert_header("x-inertia-version", "new-asset-version-hash");

    app.get("/features/events/location-event/deploy")
        .acting_as(&user)
        .from("/features/events/location-event")
        .await
        .assert_redirect_back();

    Ok(())
}

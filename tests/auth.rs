use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_screen_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn the_home_page_sends_visitors_to_log_in(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_the_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/features/forms/use-form").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn signed_in_users_skip_the_login_screen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let attempt = [("email", user.email.as_str()), ("password", "wrong-password")];

    for _ in 0..5 {
        app.post("/login").from("/login").form(attempt).await.assert_redirect();
    }

    app.post("/login")
        .from("/login")
        .form(attempt)
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn pages_share_the_signed_in_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password")
        .equals("sidebarOpen", true)
        .equals("queryMethod", true);

    app.get("/dashboard")
        .acting_as(&user)
        .cookie("sidebar_state", "false")
        .await
        .assert_inertia()
        .equals("sidebarOpen", false);

    Ok(())
}

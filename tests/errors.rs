use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn handled_errors_render_the_error_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for status in [403, 404, 500] {
        app.get(format!("/features/errors/http-exceptions/{status}"))
            .acting_as(&user)
            .await
            .assert_status(status)
            .assert_inertia()
            .component("ErrorPage")
            .equals("error.status", status);
    }

    Ok(())
}

#[laravel::test]
async fn unhandled_errors_are_plain_responses(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/features/errors/http-exceptions/unhandled")
        .acting_as(&user)
        .await
        .assert_status(418)
        .assert_see("I'm a teapot");

    app.get("/features/errors/http-exceptions/teapot")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn unknown_pages_render_the_error_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/features/does-not-exist")
        .acting_as(&user)
        .await
        .assert_not_found()
        .assert_inertia()
        .component("ErrorPage")
        .equals("error.status", 404);

    Ok(())
}

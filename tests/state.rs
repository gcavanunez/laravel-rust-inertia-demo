use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn flash_data_carries_a_message_and_its_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (path, message, kind) in [
        (
            "/features/state/flash-data",
            "This is a flash message from the server!",
            "success",
        ),
        ("/features/state/flash-data/error", "Something went wrong!", "error"),
        (
            "/features/state/flash-data/warning",
            "Please check your input.",
            "warning",
        ),
    ] {
        let page = app
            .post(path)
            .acting_as(&user)
            .from("/features/state/flash-data")
            .follow_redirects()
            .await
            .assert_inertia();

        page.component("Features/State/FlashData")
            .flash("message", message)
            .flash("type", kind);

        page.reload().await.missing_flash("message");
    }

    Ok(())
}

#[laravel::test]
async fn use_http_answers_with_json(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/http/use-http/api")
        .acting_as(&user)
        .json(json!({ "name": "Rust" }))
        .await
        .assert_ok()
        .assert_json_path("message", "Hello, Rust!")
        .assert_json_path_where("timestamp", |timestamp: String| timestamp.ends_with('Z'));

    app.post("/features/http/use-http/api")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_json_path("message", "Hello, World!");

    Ok(())
}

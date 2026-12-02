use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_are_limited_per_visitor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.freeze_time();

    for _ in 0..120 {
        app.get("/features/navigation/links").acting_as(&user).await.assert_ok();
    }

    app.get("/features/navigation/links")
        .acting_as(&user)
        .await
        .assert_too_many_requests();

    app.get("/features/navigation/links")
        .acting_as(&user)
        .with_ip([203, 0, 113, 7])
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn partial_reloads_have_their_own_higher_limit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.freeze_time();
    let version = app
        .get("/features/data-loading/polling")
        .acting_as(&user)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();

    let poll = || {
        app.get("/features/data-loading/polling")
            .acting_as(&user)
            .header("x-inertia", "true")
            .header("x-inertia-version", &version)
            .header("x-inertia-partial-component", "Features/DataLoading/Polling")
            .header("x-inertia-partial-data", "currentTime")
    };

    for _ in 0..600 {
        poll().await.assert_ok();
    }

    app.get("/dashboard").acting_as(&user).await.assert_ok();

    poll().await.assert_too_many_requests();

    app.travel(1.minutes());

    poll().await.assert_ok();

    Ok(())
}

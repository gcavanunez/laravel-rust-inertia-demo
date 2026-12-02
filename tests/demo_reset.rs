use app::events::DemoDataReset;
use app::models::{Contact, LiveVote, Note, Organization, User};
use app::seeders;
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_demo_user_is_the_only_seeded_user(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let emails = User::query().pluck(User::email).await?;
    let user = User::query().first_or_fail().await?;

    assert_eq!(emails, [User::DEMO_EMAIL]);
    assert_eq!(Organization::query().count().await?, 15);
    assert_eq!(Contact::query().count().await?, 100);
    assert_eq!(
        Contact::query()
            .filter(Contact::organization_id.is_null())
            .count()
            .await?,
        25
    );
    assert_eq!(Note::query().filter(Note::user_id.ne(user.id)).count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn resetting_replaces_the_demo_data_but_keeps_the_demo_user(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let broadcasts = broadcast::fake();
    let user = User::query().first_or_fail().await?;
    let contact = Contact::query().first_or_fail().await?;

    User::factory().create().await?;
    create!(LiveVote {
        visitor: "Visitor A",
        framework: "vue"
    })
    .await?;

    app.command("demo:reset").await.assert_successful();

    assert_eq!(User::query().pluck(User::id).await?, [user.id]);
    assert!(Contact::find(contact.id).await?.is_none());
    assert_eq!(Contact::query().count().await?, 100);
    assert_eq!(Organization::query().count().await?, 15);
    assert_eq!(LiveVote::query().count().await?, 0);

    let reset_at = DemoDataReset::reset_at()
        .await?
        .expect("the reset creates organizations");

    broadcasts.assert_broadcasted_where::<DemoDataReset>(|event| {
        event.channels == ["demo"] && event.payload["__inertia"]["props"]["demoResetAt"] == json!(reset_at)
    });

    Ok(())
}

#[laravel::test]
async fn pages_share_the_reset_time_as_a_live_prop(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let user = User::query().first_or_fail().await?;
    let reset_at = DemoDataReset::reset_at().await?;

    let page = app.get("/dashboard").acting_as(&user).await.assert_inertia();

    page.equals("demoResetAt", reset_at);

    let events: Vec<_> = page.page().metadata.live_props["demoResetAt"]
        .listeners
        .iter()
        .flat_map(|listener| listener.events.clone())
        .collect();

    assert_eq!(events, ["DemoDataReset"]);

    app.get("/login")
        .await
        .assert_inertia()
        .equals("demoResetAt", serde_json::Value::Null);

    Ok(())
}

use app::events::{CounterTicked, ReactionAdded, VoteCast};
use app::models::{Contact, LiveTick, User};
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn deferred_props_load_in_groups_and_rescue_failures(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    Contact::factory().count(2).create().await?;

    let page = app
        .get("/features/data-loading/deferred-props")
        .acting_as(&user)
        .await
        .assert_inertia();

    page.equals("quickStat", "Loaded instantly")
        .missing("slowStats")
        .deferred("default", &["slowStats", "flakyReport"])
        .deferred("heavy", &["heavyData"]);

    let version = page.page().version.clone();
    let deferred = |force_success: bool| {
        let request = app
            .get("/features/data-loading/deferred-props")
            .acting_as(&user)
            .header("x-inertia", "true")
            .header("x-inertia-version", &version)
            .header("x-inertia-partial-component", "Features/DataLoading/DeferredProps")
            .header("x-inertia-partial-data", "slowStats,flakyReport");

        if force_success {
            request.header("x-force-success", "1")
        } else {
            request
        }
    };

    deferred(false)
        .await
        .assert_json_path("props.slowStats.totalContacts", 2)
        .assert_json_missing_path("props.flakyReport")
        .assert_json_path("rescuedProps", json!(["flakyReport"]));

    deferred(true)
        .await
        .assert_json_path_where("props.flakyReport.value", |value: u32| (1000..=9999).contains(&value))
        .assert_json_missing_path("rescuedProps");

    Ok(())
}

#[laravel::test]
async fn partial_reloads_only_resolve_what_they_ask_for(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .get("/features/data-loading/partial-reloads")
        .acting_as(&user)
        .await
        .assert_inertia();

    page.has_count("users", 3).has("stats.total").has("randomNumber");

    page.reload_only(&["timestamp"])
        .await
        .has("timestamp")
        .missing("users")
        .missing("stats");

    Ok(())
}

#[laravel::test]
async fn optional_props_wait_for_a_request(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .get("/features/data-loading/when-visible")
        .acting_as(&user)
        .await
        .assert_inertia();

    page.missing("section1").missing("section2").missing("section3");

    page.reload_only(&["section2"])
        .await
        .has("section2.totalContacts")
        .missing("section1");

    Ok(())
}

#[laravel::test]
async fn prop_merging_grows_until_reset(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let path = "/features/data-loading/prop-merging";
    let partial = |reset: Option<&str>| {
        let request = app
            .get(path)
            .acting_as(&user)
            .header("x-inertia", "true")
            .header("x-inertia-partial-component", "Features/DataLoading/PropMerging")
            .header("x-inertia-partial-data", "contacts");

        match reset {
            Some(reset) => request.header("x-inertia-reset", reset),
            None => request,
        }
    };

    let first = app.get(path).acting_as(&user).await;
    let page = first.assert_inertia();

    page.has_count("contacts", 1).has_count("notifications", 1);

    let metadata = &page.page().metadata;
    assert_eq!(metadata.merge_props, ["notifications", "contacts"]);
    assert_eq!(metadata.prepend_props, ["activities"]);
    assert_eq!(metadata.match_props_on, ["contacts.id"]);

    let version = page.page().version.clone();
    let second = partial(None)
        .header("x-inertia-version", &version)
        .with_cookies_from(&first)
        .await;
    second.assert_json_count_at("props.contacts", 2);

    let third = partial(None)
        .header("x-inertia-version", &version)
        .with_cookies_from(&second)
        .await;
    third.assert_json_count_at("props.contacts", 3);

    partial(Some("contacts"))
        .header("x-inertia-version", &version)
        .with_cookies_from(&third)
        .await
        .assert_json_count_at("props.contacts", 1);

    Ok(())
}

#[laravel::test]
async fn once_props_are_remembered_by_the_client(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .get("/features/data-loading/once-props/2")
        .acting_as(&user)
        .await
        .assert_inertia();

    page.equals("page", 2)
        .has("staticData.randomId")
        .has("dynamicData.randomNumber");

    let once = &page.page().metadata.once_props;
    assert!(once.contains_key("staticData"));
    assert!(once["expiringData"].expires_at.is_some());
    assert_eq!(once["shared-once-key"].prop, "aliasedData");

    app.get("/features/data-loading/once-props/3")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn infinite_scroll_pages_by_cursor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    Contact::factory().count(12).create().await?;
    create!(Contact::factory() { is_favorite: true }).await?;

    let page = app
        .get("/features/data-loading/infinite-scroll")
        .acting_as(&user)
        .await
        .assert_inertia();

    page.has_count("contacts.data", 10);

    assert!(page.page().metadata.scroll_props.contains_key("contacts"));

    app.get("/features/data-loading/infinite-scroll?favorites=1")
        .acting_as(&user)
        .await
        .assert_inertia()
        .each("contacts.data", |contact| contact.equals("is_favorite", true).etc());

    Ok(())
}

#[laravel::test]
async fn big_integers_round_trip_exactly(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .get("/features/data-loading/big-integers")
        .acting_as(&user)
        .await
        .assert_inertia();

    page.equals("preserve", true)
        .equals("expectedOrderId", "900719925474099988");

    assert!(page.page().preserve_big_integers);

    app.get("/features/data-loading/big-integers?preserve=0")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("orderId", 900_719_925_474_099_988_i64);

    app.post("/features/data-loading/big-integers")
        .acting_as(&user)
        .from("/features/data-loading/big-integers")
        .json(json!({ "id": 900_719_925_474_099_988_i64 }))
        .header("accept", "text/html")
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("receivedOrderId", "900719925474099988");

    Ok(())
}

#[laravel::test]
async fn live_props_count_one_vote_per_visitor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let broadcasts = broadcast::fake();
    let vote = |framework: &str| {
        app.post("/features/data-loading/live-props/votes")
            .acting_as(&user)
            .with_session(json!({ "live_props_visitor": "Visitor A" }))
            .json(json!({ "framework": framework }))
    };

    vote("vue").await.assert_no_content();
    vote("vue").await.assert_no_content();
    vote("react").await.assert_no_content();

    app.post("/features/data-loading/live-props/votes")
        .acting_as(&user)
        .with_session(json!({ "live_props_visitor": "Visitor B" }))
        .json(json!({ "framework": "svelte" }))
        .await
        .assert_no_content();

    app.get("/features/data-loading/live-props")
        .acting_as(&user)
        .with_session(json!({ "live_props_visitor": "Visitor A" }))
        .await
        .assert_inertia()
        .component("Features/DataLoading/LiveProps")
        .equals("visitor", "Visitor A")
        .equals("votes", json!({ "vue": 0, "react": 1, "svelte": 1 }))
        .equals("yourVote", "react");

    broadcasts.assert_broadcasted_times::<VoteCast>(3);
    broadcasts.assert_broadcasted_where::<VoteCast>(|event| {
        event.channels == ["live-props"]
            && event.payload["visitor"] == "Visitor A"
            && event.payload["framework"] == "react"
    });

    Ok(())
}

#[laravel::test]
async fn live_props_listen_for_their_events(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let page = app
        .get("/features/data-loading/live-props")
        .acting_as(&user)
        .await
        .assert_inertia();

    let live = &page.page().metadata.live_props;
    let events = |prop: &str| {
        live[prop]
            .listeners
            .iter()
            .flat_map(|listener| listener.events.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!(events("votes"), ["VoteCast"]);
    assert_eq!(events("reactions"), ["ReactionAdded"]);
    assert_eq!(events("ticks"), ["CounterTicked"]);
    assert_eq!(live["slowTicks"].throttle, Some(3000));

    Ok(())
}

#[laravel::test]
async fn reactions_carry_the_new_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let broadcasts = broadcast::fake();

    app.post("/features/data-loading/live-props/reactions")
        .acting_as(&user)
        .json(json!({ "reaction": "party" }))
        .await
        .assert_no_content();

    broadcasts.assert_broadcasted_where::<ReactionAdded>(|event| {
        event.payload["reaction"] == "party"
            && event.payload["__inertia"]["props"]["reactions"]["party"] == 1
            && event.payload.get("reactions").is_none()
    });

    Ok(())
}

#[laravel::test]
async fn live_props_reject_unknown_options(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/data-loading/live-props/votes")
        .acting_as(&user)
        .json(json!({ "framework": "angular" }))
        .await
        .assert_invalid(&["framework"]);

    app.post("/features/data-loading/live-props/reactions")
        .acting_as(&user)
        .json(json!({ "reaction": "skull" }))
        .await
        .assert_invalid(&["reaction"]);

    Ok(())
}

#[laravel::test]
async fn bursts_tick_after_the_response(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let broadcasts = broadcast::fake();

    app.post("/features/data-loading/live-props/ticks")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_no_content();

    for _ in 0..50 {
        if LiveTick::query().count().await? == 20 {
            break;
        }

        laravel::task::sleep(std::time::Duration::from_millis(200)).await;
    }

    assert_eq!(LiveTick::query().count().await?, 20);
    broadcasts.assert_broadcasted_times::<CounterTicked>(20);

    Ok(())
}

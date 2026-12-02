pub mod reactions;
pub mod ticks;
pub mod votes;

use laravel::broadcast::Channel;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::events::{CounterTicked, ReactionAdded, VoteCast};
use crate::models::{LiveReaction, LiveTick, LiveVote};

pub const FRAMEWORKS: [&str; 3] = ["vue", "react", "svelte"];

pub const REACTIONS: [&str; 4] = ["thumbsUp", "party", "heart", "rocket"];

// Every visitor shares one public channel, so a vote in one browser refreshes the poll for everyone...
pub async fn show(session: Session) -> laravel::Result<Page> {
    let visitor = visitor(&session);
    let channel = || Channel::public("live-props");

    Ok(inertia::render(
        "Features/DataLoading/LiveProps",
        props! {
            visitor => &visitor,
            votes => inertia::lazy(async || votes().await)
                .live(inertia::on_channel::<VoteCast>(channel()?)),
            // Resolved for each visitor, which is why it refreshes rather than travelling with the event...
            yourVote => inertia::lazy(async move || {
                LiveVote::query()
                    .filter(LiveVote::visitor.eq(visitor))
                    .value(LiveVote::framework)
                    .await
            })
            .live(inertia::on_channel::<VoteCast>(channel()?)),
            reactions => inertia::lazy(async || reactions().await)
                .live(inertia::on_channel::<ReactionAdded>(channel()?)),
            ticks => inertia::lazy(async || LiveTick::query().count().await)
                .live(inertia::on_channel::<CounterTicked>(channel()?)),
            slowTicks => inertia::lazy(async || LiveTick::query().count().await)
                .live(inertia::on_channel::<CounterTicked>(channel()?))
                .throttle(3.seconds()),
        },
    ))
}

/// Everyone shares the demo login, so each browser session is its own visitor.
pub fn visitor(session: &Session) -> String {
    if let Some(visitor) = session.get::<String>("live_props_visitor") {
        return visitor;
    }

    let visitor = format!("Visitor {}", laravel::str::random(6).to_uppercase());

    session.put("live_props_visitor", &visitor);

    visitor
}

async fn votes() -> laravel::Result<Map<String, Value>> {
    let votes = LiveVote::query().pluck(LiveVote::framework).await?;

    Ok(tally(&FRAMEWORKS, &votes))
}

pub async fn reactions() -> laravel::Result<Map<String, Value>> {
    let reactions = LiveReaction::query().pluck(LiveReaction::reaction).await?;

    Ok(tally(&REACTIONS, &reactions))
}

fn tally(choices: &[&str], picks: &[String]) -> Map<String, Value> {
    choices
        .iter()
        .map(|choice| {
            let count = picks.iter().filter(|pick| pick == choice).count();

            (choice.to_string(), Value::from(count))
        })
        .collect()
}

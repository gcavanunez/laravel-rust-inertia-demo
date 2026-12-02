use std::collections::BTreeMap;

use laravel::broadcast::{Broadcast, Channel};
use laravel::event::Event;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::Organization;

#[derive(Event)]
#[event(broadcast(public = "live-props", immediately))]
pub struct VoteCast {
    pub visitor: String,
    pub framework: String,
}

#[derive(Event)]
#[event(broadcast(immediately))]
pub struct ReactionAdded {
    pub visitor: String,
    pub reaction: String,
    pub(crate) reactions: BTreeMap<String, i64>,
}

impl Broadcast for ReactionAdded {
    fn broadcast_on(&self) -> laravel::Result<Vec<Channel>> {
        Ok(vec![Channel::public("live-props")?])
    }

    // The counts are the same for every visitor, so pages write them straight into the prop...
    fn broadcast_props(&self) -> laravel::Result<Value> {
        Ok(json!({ "reactions": self.reactions }))
    }
}

#[derive(Event)]
#[event(broadcast(public = "live-props", immediately))]
pub struct CounterTicked {}

#[derive(Event)]
#[event(broadcast(immediately))]
pub struct DemoDataReset {
    pub(crate) reset_at: Option<Timestamp>,
}

impl DemoDataReset {
    /// Only `demo:reset` creates organizations, so the oldest one marks the last reset.
    pub async fn reset_at() -> laravel::Result<Option<Timestamp>> {
        Organization::query().min(Organization::created_at).await
    }
}

impl Broadcast for DemoDataReset {
    fn broadcast_on(&self) -> laravel::Result<Vec<Channel>> {
        Ok(vec![Channel::public("demo")?])
    }

    fn broadcast_props(&self) -> laravel::Result<Value> {
        Ok(json!({ "demoResetAt": self.reset_at }))
    }
}

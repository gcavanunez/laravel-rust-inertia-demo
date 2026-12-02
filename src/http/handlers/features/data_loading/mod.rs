pub mod big_integers;
pub mod deferred_props;
pub mod infinite_scroll;
pub mod live_props;
pub mod once_props;
pub mod optional_props;
pub mod partial_reloads;
pub mod polling;
pub mod prop_merging;
pub mod when_visible;

use serde_json::{Value, json};

use crate::models::Contact;

fn summaries(contacts: &[Contact]) -> Vec<Value> {
    contacts
        .iter()
        .map(|contact| json!({ "id": contact.id, "name": contact.name() }))
        .collect()
}

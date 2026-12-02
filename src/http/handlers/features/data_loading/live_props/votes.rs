use laravel::broadcast;
use laravel::http::NoContent;
use laravel::model::{create, update};
use laravel::prelude::*;

use super::visitor;
use crate::events::VoteCast;
use crate::models::LiveVote;

#[laravel::input]
#[serde(rename_all = "camelCase")]
#[validate(authenticated)]
pub struct Vote {
    #[validate(required, one_of("vue", "react", "svelte"))]
    pub framework: String,
    #[serde(default)]
    pub to_others: bool,
}

// One vote per visitor, so voting again moves the vote...
pub async fn store(session: Session, Valid(vote): Valid<Vote>) -> laravel::Result<NoContent> {
    let visitor = visitor(&session);

    let existing = LiveVote::query().filter(LiveVote::visitor.eq(&visitor)).first().await?;

    match existing {
        Some(current) if current.framework == vote.framework => return Ok(NoContent),
        Some(mut current) => {
            update!(current {
                framework: &vote.framework
            })
            .await?
        }
        None => {
            create!(LiveVote {
                visitor: &visitor,
                framework: &vote.framework
            })
            .await?;
        }
    }

    let cast = broadcast::event(VoteCast {
        visitor,
        framework: vote.framework,
    });

    if vote.to_others {
        cast.to_others().await?;
    } else {
        cast.await?;
    }

    Ok(NoContent)
}

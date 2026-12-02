use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;

use super::{reactions, visitor};
use crate::events::ReactionAdded;
use crate::models::LiveReaction;

#[laravel::input]
#[validate(authenticated)]
pub struct Reaction {
    #[validate(required, one_of("thumbsUp", "party", "heart", "rocket"))]
    pub reaction: String,
}

pub async fn store(session: Session, Valid(input): Valid<Reaction>) -> laravel::Result<NoContent> {
    let visitor = visitor(&session);

    create!(LiveReaction {
        visitor: &visitor,
        reaction: &input.reaction
    })
    .await?;

    let reactions = reactions()
        .await?
        .into_iter()
        .map(|(reaction, count)| (reaction, count.as_i64().unwrap_or_default()))
        .collect();

    ReactionAdded {
        visitor,
        reaction: input.reaction,
        reactions,
    }
    .dispatch()
    .await?;

    Ok(NoContent)
}

use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use laravel::task;

use crate::events::CounterTicked;
use crate::models::LiveTick;

// Broadcast after the response, so the page sees the events arrive over time...
pub async fn store() -> laravel::Result<NoContent> {
    task::background(async {
        for _ in 0..20 {
            create!(LiveTick {}).await?;

            CounterTicked {}.dispatch().await?;

            task::sleep(200.milliseconds()).await;
        }

        Ok(())
    })?;

    Ok(NoContent)
}

use laravel::console::{Console, command};
use laravel::db;

use crate::events::DemoDataReset;
use crate::models::{Contact, LiveReaction, LiveTick, LiveVote, Note, Organization, User};
use crate::seeders;

/// Replace the demo data, keeping the demo user signed in.
#[command("demo:reset")]
pub async fn demo_reset(console: &mut Console) -> laravel::Result<()> {
    reset().await?;

    console.success("The demo data was reset.");

    Ok(())
}

// Unlike migrate:fresh, this leaves the shared login and everyone's session alone...
pub async fn reset() -> laravel::Result<()> {
    db::transaction(async |_| {
        Note::query().delete().await?;
        Contact::query().delete().await?;
        Organization::query().delete().await?;
        LiveVote::query().delete().await?;
        LiveReaction::query().delete().await?;
        LiveTick::query().delete().await?;

        User::query()
            .filter(User::email.ne(User::DEMO_EMAIL))
            .delete()
            .await?;

        seeders::demo_data().await
    })
    .await?;

    DemoDataReset {
        reset_at: DemoDataReset::reset_at().await?,
    }
    .dispatch()
    .await
}

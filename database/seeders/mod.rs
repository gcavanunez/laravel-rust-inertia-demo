mod demo_data;
mod users;

use laravel::db::seeder;

pub use demo_data::demo_data;
pub use users::users;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    demo_data().await?;

    Ok(())
}

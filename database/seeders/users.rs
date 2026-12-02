use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder]
pub async fn users() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: User::DEMO_EMAIL,
    })
    .await?;

    Ok(())
}

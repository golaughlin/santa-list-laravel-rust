use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Child, Present, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Child::factory()
        .nice()
        .count(8)
        .has(Child::presents, Present::factory().count(3))
        .create()
        .await?;

    Child::factory()
        .naughty()
        .count(4)
        .has(Child::presents, Present::factory().count(2))
        .create()
        .await?;

    Ok(())
}

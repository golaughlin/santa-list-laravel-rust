use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Child, Toy, User};

const TOYS: [&str; 12] = [
    "Red bicycle",
    "Teddy bear",
    "Wooden train set",
    "Telescope",
    "Board game",
    "Building blocks",
    "Doll house",
    "Remote control car",
    "Art set",
    "Kite",
    "Snow sled",
    "Jigsaw puzzle",
];

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let mut toys = Vec::new();
    for name in TOYS {
        toys.push(create!(Toy { name }).await?);
    }

    let mut children = Child::factory().nice().count(8).create().await?;
    children.extend(Child::factory().naughty().count(4).create().await?);

    for (index, child) in children.iter().enumerate() {
        for toy in toys.iter().cycle().skip(index * 2).take(3) {
            create!(child.presents() { toy }).await?;
        }
    }

    Ok(())
}

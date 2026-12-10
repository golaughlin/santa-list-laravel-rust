use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Child;

#[model]
pub struct Present {
    pub id: u64,
    pub child_id: u64,
    pub name: String,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub child: BelongsTo<Child>,
}

#[factory(Present)]
pub struct PresentFactory;

impl PresentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Present> {
        create!(Present {
            child: Child::factory(),
            name: fake.words(2),
        })
    }
}

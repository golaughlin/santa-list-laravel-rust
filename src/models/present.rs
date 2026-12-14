use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Child, Toy};

#[model]
pub struct Present {
    pub id: u64,
    pub child_id: u64,
    pub toy_id: u64,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub child: BelongsTo<Child>,
    #[belongs_to]
    pub toy: BelongsTo<Toy>,
}

#[factory(Present)]
pub struct PresentFactory;

impl PresentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Present> {
        create!(Present {
            child: Child::factory(),
            toy: Toy::factory(),
        })
    }
}

use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Present;

#[model]
pub struct Toy {
    pub id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub presents: HasMany<Present>,
}

#[factory(Toy)]
pub struct ToyFactory;

impl ToyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Toy> {
        create!(Toy {
            name: fake.unique().word(),
        })
    }
}

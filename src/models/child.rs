use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::models::Present;
use crate::support::countries;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Boy,
    Girl,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    Nice,
    Naughty,
}

#[model]
pub struct Child {
    pub id: u64,
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: Date,
    pub gender: Gender,
    pub street_address: String,
    pub city: String,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: String,
    #[default]
    pub standing: Standing,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub presents: HasMany<Present>,
}

#[factory(Child)]
pub struct ChildFactory;

impl ChildFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Child> {
        let country = fake.pick(countries::all());
        let region = fake.pick(&country.regions);

        create!(Child {
            first_name: fake.first_name(),
            last_name: fake.last_name(),
            date_of_birth: fake.past_date(12.years()),
            gender: *fake.pick(&[Gender::Boy, Gender::Girl, Gender::Other]),
            street_address: fake.street_address(),
            city: fake.city(),
            region,
            postal_code: fake.postal_code(),
            country: &country.name,
        })
    }

    pub fn nice(self) -> Self {
        self.state(|child, _| child.standing(Standing::Nice))
    }

    pub fn naughty(self) -> Self {
        self.state(|child, _| child.standing(Standing::Naughty))
    }
}

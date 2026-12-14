use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::children;
use crate::models::{Child, Present, Toy};

#[laravel::input(fills = Present)]
#[validate(anyone)]
pub struct PresentForm {
    #[fill(skip)]
    #[validate(required, max_length(255))]
    pub toy: String,
    #[validate(max_length(1000))]
    pub notes: Option<String>,
}

pub async fn store(child: Child, Valid(input): Valid<PresentForm>) -> laravel::Result<Redirect> {
    let toy = Toy::first_or_create(Toy::name.eq(&input.toy), create!(Toy { .. })).await?;

    let already_wanted = child.presents().filter(Present::toy_id.eq(toy.id)).exists().await?;

    if already_wanted {
        invalid!(toy => format!("{} is already on {}'s wish list.", toy.name, child.first_name));
    }

    create!(child.presents() { toy: &toy, ..&input }).await?;

    Ok(redirect!(children::show, &child))
}

pub async fn destroy(present: Present) -> laravel::Result<Redirect> {
    let child_id = present.child_id;
    present.delete().await?;

    Ok(redirect!(children::show, child_id))
}

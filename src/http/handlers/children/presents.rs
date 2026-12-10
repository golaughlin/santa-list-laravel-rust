use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::children;
use crate::models::{Child, Present};

#[laravel::input(fills = Present)]
#[validate(anyone)]
pub struct PresentForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(1000))]
    pub notes: Option<String>,
}

pub async fn store(child: Child, Valid(input): Valid<PresentForm>) -> laravel::Result<Redirect> {
    create!(child.presents() { ..input }).await?;

    Ok(redirect!(children::show, &child))
}

pub async fn destroy(present: Present) -> laravel::Result<Redirect> {
    let child_id = present.child_id;
    present.delete().await?;

    Ok(redirect!(children::show, child_id))
}

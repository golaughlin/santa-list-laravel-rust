use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Present, Toy};

#[laravel::input(fills = Toy)]
#[validate(anyone)]
pub struct NewToy {
    #[validate(required, max_length(255), unique(Toy::name))]
    pub name: String,
}

#[laravel::input(fills = Toy)]
#[validate(anyone)]
pub struct ToyForm {
    #[validate(required, max_length(255), unique(Toy::name, ignore = route("toy")))]
    pub name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let toys = Toy::query()
        .with_count(Toy::presents)
        .order_by(Toy::presents.count().desc())
        .order_by(Toy::name)
        .order_by(Toy::id)
        .get()
        .await?;

    Ok(inertia::render("Toys/Index", props! { toys }))
}

pub async fn store(Valid(input): Valid<NewToy>) -> laravel::Result<Redirect> {
    let toy = create!(Toy { ..input }).await?;

    inertia::flash("toast", format!("{} was added to the catalogue.", toy.name))?;

    Ok(redirect!(index))
}

pub async fn show(mut toy: Toy) -> laravel::Result<Page> {
    toy.load(
        Toy::presents
            .with(Present::child)
            .query(|presents| presents.order_by(Present::id)),
    )
    .await?;

    Ok(inertia::render("Toys/Show", props! { toy }))
}

pub async fn update(mut toy: Toy, Valid(input): Valid<ToyForm>) -> laravel::Result<Redirect> {
    update!(toy { ..input }).await?;

    inertia::flash("toast", format!("Renamed to {}.", toy.name))?;

    Ok(redirect!(show, &toy))
}

pub async fn destroy(toy: Toy) -> laravel::Result<Redirect> {
    let name = toy.name.clone();
    toy.delete().await?;

    inertia::flash("toast", format!("{name} was removed from every wish list."))?;

    Ok(redirect!(index))
}

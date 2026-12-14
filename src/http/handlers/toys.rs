use laravel::db::Order;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use serde::{Deserialize, Serialize};

use crate::models::{Present, Toy};
use crate::support::sorting::SortDirection;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ToySort {
    #[default]
    Wanted,
    Name,
}

#[laravel::query]
pub struct ToyFilters {
    #[default]
    pub sort: ToySort,
    #[default = SortDirection::Desc]
    pub direction: SortDirection,
}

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

pub async fn index(Query(filters): Query<ToyFilters>) -> laravel::Result<Page> {
    let mut toys = Toy::query().with_count(Toy::presents);

    for order in sort_order(filters.sort, filters.direction) {
        toys = toys.order_by(order);
    }

    let toys = toys.order_by(Toy::id).get().await?;

    Ok(inertia::render(
        "Toys/Index",
        props! { toys, sort => filters.sort, direction => filters.direction },
    ))
}

fn sort_order(sort: ToySort, direction: SortDirection) -> Vec<Order> {
    use SortDirection::{Asc, Desc};

    match (sort, direction) {
        (ToySort::Wanted, Asc) => vec![Toy::presents.count().asc(), Toy::name.asc()],
        (ToySort::Wanted, Desc) => vec![Toy::presents.count().desc(), Toy::name.asc()],
        (ToySort::Name, Asc) => vec![Toy::name.asc()],
        (ToySort::Name, Desc) => vec![Toy::name.desc()],
    }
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

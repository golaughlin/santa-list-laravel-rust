pub mod presents;

use laravel::db::Order;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::{Deserialize, Serialize};

use crate::models::{Child, Gender, Present, Standing, Toy};
use crate::support::countries;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ChildSort {
    #[default]
    Name,
    Age,
    Location,
    Presents,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

#[laravel::query]
pub struct ChildFilters {
    pub standing: Option<Standing>,
    #[default]
    pub sort: ChildSort,
    #[default]
    pub direction: SortDirection,
}

#[laravel::input(fills = Child)]
#[validate(anyone)]
pub struct ChildForm {
    #[validate(required, max_length(255), label = "first name")]
    pub first_name: String,
    #[validate(required, max_length(255), label = "last name")]
    pub last_name: String,
    #[validate(required, today_or_before, label = "date of birth")]
    pub date_of_birth: Date,
    #[validate(required)]
    pub gender: Gender,
    #[validate(required, max_length(255), label = "street address")]
    pub street_address: String,
    #[validate(required, max_length(255))]
    pub city: String,
    #[validate(RegionOfCountry, label = "state or region")]
    pub region: Option<String>,
    #[validate(max_length(32), label = "postal code")]
    pub postal_code: Option<String>,
    #[validate(required, KnownCountry)]
    pub country: String,
    #[validate(required)]
    pub standing: Standing,
}

pub struct KnownCountry;

impl ValidationRule for KnownCountry {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).and_then(countries::find) {
            Some(_) => Ok(()),
            None => Err(field.reject("Choose a :attribute from the list.")),
        }
    }
}

pub struct RegionOfCountry;

impl ValidationRule for RegionOfCountry {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let region = field.value.and_then(|value| value.as_str());
        let country = field
            .get("country")
            .and_then(|value| value.as_str())
            .and_then(countries::find);

        match (region, country) {
            (Some(region), Some(country)) if country.has_region(region) => Ok(()),
            // An unknown country already fails its own rule...
            (_, None) => Ok(()),
            _ => Err(field.reject("Choose a :attribute in the selected country.")),
        }
    }
}

pub async fn index(Query(filters): Query<ChildFilters>) -> laravel::Result<Page> {
    let mut children = Child::query().with_count(Child::presents);

    if let Some(standing) = filters.standing {
        children = children.filter(Child::standing.eq(standing));
    }

    for order in sort_order(filters.sort, filters.direction) {
        children = children.order_by(order);
    }

    let children = children.order_by(Child::id).get().await?;

    Ok(inertia::render(
        "Children/Index",
        props! {
            children,
            standing => filters.standing,
            sort => filters.sort,
            direction => filters.direction,
        },
    ))
}

// Youngest first reads as ascending age, so age sorts by date of birth in reverse...
fn sort_order(sort: ChildSort, direction: SortDirection) -> Vec<Order> {
    use SortDirection::{Asc, Desc};

    match (sort, direction) {
        (ChildSort::Name, Asc) => vec![Child::last_name.asc(), Child::first_name.asc()],
        (ChildSort::Name, Desc) => vec![Child::last_name.desc(), Child::first_name.desc()],
        (ChildSort::Age, Asc) => vec![Child::date_of_birth.desc()],
        (ChildSort::Age, Desc) => vec![Child::date_of_birth.asc()],
        (ChildSort::Location, Asc) => vec![Child::country.asc(), Child::city.asc()],
        (ChildSort::Location, Desc) => vec![Child::country.desc(), Child::city.desc()],
        (ChildSort::Presents, Asc) => vec![Child::presents.count().asc()],
        (ChildSort::Presents, Desc) => vec![Child::presents.count().desc()],
    }
}

pub async fn create() -> Page {
    inertia::render("Children/Create", props! {})
}

pub async fn store(Valid(input): Valid<ChildForm>) -> laravel::Result<Redirect> {
    let child = create!(Child { ..input }).await?;

    inertia::flash("toast", format!("{} was added to the list.", child.first_name))?;

    Ok(redirect!(show, &child))
}

pub async fn show(mut child: Child) -> laravel::Result<Page> {
    child
        .load(
            Child::presents
                .with(Present::toy)
                .query(|presents| presents.order_by(Present::id)),
        )
        .await?;

    let toys = Toy::query().order_by(Toy::name).pluck(Toy::name).await?;

    Ok(inertia::render("Children/Show", props! { child, toys }))
}

pub async fn edit(child: Child) -> Page {
    inertia::render("Children/Edit", props! { child })
}

pub async fn update(mut child: Child, Valid(input): Valid<ChildForm>) -> laravel::Result<Redirect> {
    update!(child { ..input }).await?;

    inertia::flash("toast", format!("{}'s details were saved.", child.first_name))?;

    Ok(redirect!(show, &child))
}

pub async fn destroy(child: Child) -> laravel::Result<Redirect> {
    let name = child.first_name.clone();
    child.delete().await?;

    inertia::flash("toast", format!("{name} was removed from the list."))?;

    Ok(redirect!(index))
}

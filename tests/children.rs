use app::http::handlers::children;
use app::models::{Child, Present, Standing, Toy};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

const VALID_CHILD: [(&str, &str); 10] = [
    ("first_name", "Ada"),
    ("last_name", "Lovelace"),
    ("date_of_birth", "2017-12-10"),
    ("gender", "girl"),
    ("street_address", "12 Snowy Lane"),
    ("city", "London"),
    ("region", ""),
    ("postal_code", "W1 1AA"),
    ("country", "United Kingdom"),
    ("standing", "nice"),
];

#[laravel::test]
async fn the_list_shows_every_child_with_their_present_count(app: Application) -> laravel::Result<()> {
    let child = create!(Child::factory() { last_name: "Andersen" }).await?;
    Present::factory()
        .for_(Present::child, &child)
        .count(2)
        .create()
        .await?;
    create!(Child::factory() { last_name: "Zimmer" }).await?;

    app.get("/children")
        .await
        .assert_inertia()
        .component("Children/Index")
        .has_count("children", 2)
        .equals("children.0.last_name", "Andersen")
        .equals("children.0.presents_count", 2);

    Ok(())
}

#[laravel::test]
async fn the_list_can_be_filtered_to_naughty_children(app: Application) -> laravel::Result<()> {
    let naughty = Child::factory().naughty().create().await?;
    Child::factory().nice().create().await?;

    app.get("/children?standing=naughty")
        .await
        .assert_inertia()
        .has_count("children", 1)
        .equals("children.0.id", naughty.id)
        .equals("standing", "naughty");

    Ok(())
}

#[laravel::test]
async fn the_list_can_be_sorted_by_age(app: Application) -> laravel::Result<()> {
    let older = create!(Child::factory() { date_of_birth: date(2015, 3, 1) }).await?;
    let younger = create!(Child::factory() { date_of_birth: date(2020, 6, 1) }).await?;

    app.get("/children?sort=age")
        .await
        .assert_inertia()
        .equals("children.0.id", younger.id)
        .equals("children.1.id", older.id)
        .equals("sort", "age")
        .equals("direction", "asc");

    app.get("/children?sort=age&direction=desc")
        .await
        .assert_inertia()
        .equals("children.0.id", older.id);

    Ok(())
}

#[laravel::test]
async fn the_list_can_be_sorted_by_location(app: Application) -> laravel::Result<()> {
    create!(Child::factory() { country: "Norway", city: "Oslo" }).await?;
    create!(Child::factory() { country: "Canada", city: "Toronto" }).await?;
    create!(Child::factory() { country: "Canada", city: "Montreal" }).await?;

    app.get("/children?sort=location")
        .await
        .assert_inertia()
        .equals("children.0.city", "Montreal")
        .equals("children.1.city", "Toronto")
        .equals("children.2.city", "Oslo");

    Ok(())
}

#[laravel::test]
async fn an_unknown_sort_falls_back_to_name(app: Application) -> laravel::Result<()> {
    create!(Child::factory() { last_name: "Zimmer" }).await?;
    create!(Child::factory() { last_name: "Andersen" }).await?;

    app.get("/children?sort=height&direction=sideways")
        .await
        .assert_inertia()
        .equals("children.0.last_name", "Andersen")
        .equals("sort", "name")
        .equals("direction", "asc");

    Ok(())
}

#[laravel::test]
async fn a_child_can_be_added_to_the_list(app: Application) -> laravel::Result<()> {
    app.post("/children").form(VALID_CHILD).await.assert_redirect();

    let child = Child::first_where(Child::last_name.eq("Lovelace"))
        .await?
        .expect("child was created");
    assert_eq!(child.standing, Standing::Nice);
    assert_eq!(child.region, None);
    assert_eq!(child.date_of_birth.to_string(), "2017-12-10");

    Ok(())
}

#[laravel::test]
async fn adding_a_child_validates_the_input(app: Application) -> laravel::Result<()> {
    app.post("/children")
        .form([
            ("first_name", ""),
            ("date_of_birth", "2999-01-01"),
            ("gender", "reindeer"),
            ("standing", "jolly"),
        ])
        .await
        .assert_invalid(&[
            "first_name",
            "last_name",
            "date_of_birth",
            "gender",
            "standing",
            "country",
        ]);

    app.assert_database_count("children", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_child_can_be_given_a_region_in_their_country(app: Application) -> laravel::Result<()> {
    app.post("/children")
        .form(child_form("region", "London"))
        .await
        .assert_redirect();

    app.assert_database_has(
        "children",
        json!({ "last_name": "Lovelace", "country": "United Kingdom", "region": "London" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_country_must_come_from_the_list(app: Application) -> laravel::Result<()> {
    app.post("/children")
        .form(child_form("country", "Narnia"))
        .await
        .assert_invalid(&["country"]);

    app.assert_database_count("children", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_region_must_belong_to_the_country(app: Application) -> laravel::Result<()> {
    app.post("/children")
        .form(child_form("region", "Alberta"))
        .await
        .assert_invalid(&["region"]);

    app.assert_database_count("children", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_child_page_shows_their_wish_list(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;
    let bicycle = create!(Toy { name: "Red bicycle" }).await?;
    create!(child.presents() { toy: &bicycle }).await?;

    app.get(route!(children::show, &child)?)
        .await
        .assert_inertia()
        .component("Children/Show")
        .equals("child.id", child.id)
        .has_count("child.presents", 1)
        .equals("child.presents.0.toy.name", "Red bicycle")
        .equals("toys", json!(["Red bicycle"]));

    Ok(())
}

#[laravel::test]
async fn a_child_can_be_moved_to_the_naughty_list(app: Application) -> laravel::Result<()> {
    let child = Child::factory().nice().create().await?;

    app.put(route!(children::update, &child)?)
        .form(child_form("standing", "naughty"))
        .await
        .assert_redirect_to(route!(children::show, &child)?);

    let child = Child::find_or_fail(child.id).await?;
    assert_eq!(child.standing, Standing::Naughty);
    assert_eq!(child.first_name, "Ada");

    Ok(())
}

#[laravel::test]
async fn removing_a_child_also_removes_their_presents(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;
    let sled = Toy::factory().create().await?;
    let present = create!(child.presents() { toy: &sled }).await?;

    app.delete(route!(children::destroy, &child)?)
        .await
        .assert_redirect_to(route!(children::index)?);

    app.assert_model_missing(&child).await;
    app.assert_model_missing(&present).await;

    Ok(())
}

fn child_form(field: &'static str, value: &'static str) -> [(&'static str, &'static str); 10] {
    VALID_CHILD.map(|(name, default)| (name, if name == field { value } else { default }))
}

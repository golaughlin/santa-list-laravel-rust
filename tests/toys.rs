use app::http::handlers::toys;
use app::models::{Child, Present, Toy};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_catalogue_lists_the_most_wanted_toys_first(app: Application) -> laravel::Result<()> {
    let kite = create!(Toy { name: "Kite" }).await?;
    let sled = create!(Toy { name: "Sled" }).await?;
    Present::factory().for_(Present::toy, &sled).count(2).create().await?;
    Present::factory().for_(Present::toy, &kite).create().await?;

    app.get("/toys")
        .await
        .assert_inertia()
        .component("Toys/Index")
        .has_count("toys", 2)
        .equals("toys.0.name", "Sled")
        .equals("toys.0.presents_count", 2)
        .equals("toys.1.presents_count", 1);

    Ok(())
}

#[laravel::test]
async fn a_toy_page_shows_who_wants_it(app: Application) -> laravel::Result<()> {
    let toy = Toy::factory().create().await?;
    let child = create!(Child::factory() { first_name: "Ada" }).await?;
    create!(child.presents() { toy: &toy }).await?;

    app.get(route!(toys::show, &toy)?)
        .await
        .assert_inertia()
        .component("Toys/Show")
        .has_count("toy.presents", 1)
        .equals("toy.presents.0.child.first_name", "Ada");

    Ok(())
}

#[laravel::test]
async fn a_toy_can_be_renamed(app: Application) -> laravel::Result<()> {
    let toy = create!(Toy { name: "Lego" }).await?;

    app.put(route!(toys::update, &toy)?)
        .form([("name", "Building blocks")])
        .await
        .assert_redirect_to(route!(toys::show, &toy)?);

    assert_eq!(Toy::find_or_fail(toy.id).await?.name, "Building blocks");

    Ok(())
}

#[laravel::test]
async fn a_toy_cannot_take_another_toys_name(app: Application) -> laravel::Result<()> {
    create!(Toy { name: "Kite" }).await?;
    let toy = create!(Toy { name: "Sled" }).await?;

    app.put(route!(toys::update, &toy)?)
        .form([("name", "Kite")])
        .await
        .assert_invalid(&["name"]);

    app.put(route!(toys::update, &toy)?)
        .form([("name", "Sled")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn deleting_a_toy_removes_it_from_every_wish_list(app: Application) -> laravel::Result<()> {
    let toy = Toy::factory().create().await?;
    let present = Present::factory().for_(Present::toy, &toy).create().await?;

    app.delete(route!(toys::destroy, &toy)?)
        .await
        .assert_redirect_to(route!(toys::index)?);

    app.assert_model_missing(&toy).await;
    app.assert_model_missing(&present).await;
    app.assert_database_has("children", json!({ "id": present.child_id }))
        .await;

    Ok(())
}

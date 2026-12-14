use app::http::handlers::children::{self, presents};
use app::models::{Child, Present, Toy};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_toy_is_added_to_the_catalogue_and_the_wish_list(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;

    app.post(route!(presents::store, &child)?)
        .form([("toy", "Telescope"), ("notes", "The blue one")])
        .await
        .assert_redirect_to(route!(children::show, &child)?);

    let telescope = Toy::first_where(Toy::name.eq("Telescope"))
        .await?
        .expect("toy was created");
    app.assert_database_has(
        "presents",
        json!({ "child_id": child.id, "toy_id": telescope.id, "notes": "The blue one" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn children_wanting_the_same_toy_share_it(app: Application) -> laravel::Result<()> {
    let kite = create!(Toy { name: "Kite" }).await?;
    let child = Child::factory().create().await?;

    app.post(route!(presents::store, &child)?)
        .form([("toy", "Kite")])
        .await
        .assert_redirect();

    app.assert_database_count("toys", 1).await;
    app.assert_database_has("presents", json!({ "child_id": child.id, "toy_id": kite.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_toy_cannot_be_on_the_same_wish_list_twice(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;
    let kite = create!(Toy { name: "Kite" }).await?;
    create!(child.presents() { toy: &kite }).await?;

    app.post(route!(presents::store, &child)?)
        .form([("toy", "Kite")])
        .await
        .assert_invalid(&["toy"]);

    app.assert_database_count("presents", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_present_needs_a_toy(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;

    app.post(route!(presents::store, &child)?)
        .form([("toy", "")])
        .await
        .assert_invalid(&["toy"]);

    app.assert_database_count("presents", 0).await;
    app.assert_database_count("toys", 0).await;

    Ok(())
}

#[laravel::test]
async fn removing_a_present_keeps_the_toy_in_the_catalogue(app: Application) -> laravel::Result<()> {
    let present = Present::factory().create().await?;

    app.delete(route!(presents::destroy, &present)?)
        .await
        .assert_redirect_to(route!(children::show, present.child_id)?);

    app.assert_model_missing(&present).await;
    app.assert_database_has("toys", json!({ "id": present.toy_id })).await;

    Ok(())
}

#[laravel::test]
async fn adding_a_present_to_a_missing_child_is_not_found(app: Application) {
    app.post("/children/999999/presents")
        .form([("toy", "Kite")])
        .await
        .assert_not_found();
}

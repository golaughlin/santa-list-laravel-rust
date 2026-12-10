use app::http::handlers::children::{self, presents};
use app::models::Child;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_present_can_be_added_to_a_wish_list(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;

    app.post(route!(presents::store, &child)?)
        .form([("name", "Telescope"), ("notes", "The blue one")])
        .await
        .assert_redirect_to(route!(children::show, &child)?);

    app.assert_database_has(
        "presents",
        json!({ "child_id": child.id, "name": "Telescope", "notes": "The blue one" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_present_needs_a_name(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;

    app.post(route!(presents::store, &child)?)
        .form([("name", "")])
        .await
        .assert_invalid(&["name"]);

    app.assert_database_count("presents", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_present_can_be_removed_from_a_wish_list(app: Application) -> laravel::Result<()> {
    let child = Child::factory().create().await?;
    let present = create!(child.presents() { name: "Yo-yo" }).await?;

    app.delete(route!(presents::destroy, &present)?)
        .await
        .assert_redirect_to(route!(children::show, &child)?);

    app.assert_model_missing(&present).await;
    app.assert_model_exists(&child).await;

    Ok(())
}

#[laravel::test]
async fn adding_a_present_to_a_missing_child_is_not_found(app: Application) {
    app.post("/children/999999/presents")
        .form([("name", "Kite")])
        .await
        .assert_not_found();
}

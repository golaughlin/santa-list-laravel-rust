use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_redirects_to_the_children_list(app: Application) {
    app.get("/").await.assert_redirect_to("/children");
}

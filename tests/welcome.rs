use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_hitting_root_redirect_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

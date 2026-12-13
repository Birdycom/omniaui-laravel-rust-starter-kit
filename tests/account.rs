use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.assert_database_missing("users", json!({ "id": user.id })).await;

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_does_not_delete_the_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    app.assert_database_has("users", json!({ "id": user.id })).await;

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_current_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn the_appearance_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/appearance");

    Ok(())
}

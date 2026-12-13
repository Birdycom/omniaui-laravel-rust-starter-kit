use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_the_settings(app: Application) {
    app.get("/settings/profile").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_settings_redirect_to_the_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/settings/profile");

    Ok(())
}

#[laravel::test]
async fn the_profile_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/profile");

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_name(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Customer 1"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile");

    app.assert_database_has("users", json!({ "id": user.id, "name": "Customer 1" }))
        .await;
    assert!(mail.queued::<VerificationEmail>().is_empty());

    Ok(())
}

#[laravel::test]
async fn changing_the_email_requires_verification_again(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Customer 1"), ("email", "info@company1.example")])
        .await
        .assert_redirect_to("/settings/profile");

    app.assert_database_has(
        "users",
        json!({ "id": user.id, "email": "info@company1.example", "email_verified_at": null }),
    )
    .await;
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn the_email_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Customer 1"), ("email", other.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_verification_notice_renders_for_unverified_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/verify-email");

    Ok(())
}

#[laravel::test]
async fn verified_users_skip_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link).acting_as(&user).await.assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn a_tampered_verification_link_is_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = emails[0].mailable().url.clone();

    // Replace the hash (the path segment after the last "/" up to "?") with "wrong".
    let path = link
        .trim_start_matches("http://127.0.0.1")
        .trim_start_matches("https://127.0.0.1");
    let after_last_slash = path.rsplit('/').next().unwrap_or("");
    let hash = after_last_slash.split('?').next().unwrap_or("");
    let tampered = link.replacen(hash, "wrong", 1);

    app.get(&tampered)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    Ok(())
}

#[laravel::test]
async fn the_confirm_password_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/confirm-password");

    Ok(())
}

#[laravel::test]
async fn the_security_page_asks_for_the_password_first(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_not_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn a_confirmed_password_opens_the_security_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let first = app.get("/settings/security").acting_as(&user).await;
    first.assert_redirect_to("/user/confirm-password");

    app.post("/user/confirm-password")
        .acting_as(&user)
        .with_cookies_from(&first)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/settings/security");

    Ok(())
}

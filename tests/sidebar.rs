use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_sidebar_is_open_by_default(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("sidebarOpen", true);

    Ok(())
}

#[laravel::test]
async fn the_sidebar_remembers_it_was_closed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    // The browser sends the cookie as the frontend wrote it: not encrypted.
    app.get("/dashboard")
        .acting_as(&user)
        .header("Cookie", "sidebar_state=false")
        .await
        .assert_inertia()
        .equals("sidebarOpen", false);

    Ok(())
}

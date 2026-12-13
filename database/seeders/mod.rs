use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// The demo account: log in with demo@omniaui.test / password.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Customer 1",
        email: "demo@omniaui.test",
        password: "password",
    })
    .await?;

    Ok(())
}

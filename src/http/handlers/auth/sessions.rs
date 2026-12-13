use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest};
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/login", props! { canResetPassword => true, demo => demo_login() })
}

/// The demo account to prefill on the login form, when DEMO_EMAIL and DEMO_PASSWORD are set.
fn demo_login() -> Option<serde_json::Value> {
    let email = std::env::var("DEMO_EMAIL").ok().filter(|value| !value.is_empty())?;
    let password = std::env::var("DEMO_PASSWORD").ok().filter(|value| !value.is_empty())?;
    Some(json!({ "email": email, "password": password }))
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if rate_limit::check(&key, limit).await?.is_err() {
        return Err(InvalidInput::new()
            .with("email", "Too many login attempts. Please try again later.")
            .into());
    }

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}

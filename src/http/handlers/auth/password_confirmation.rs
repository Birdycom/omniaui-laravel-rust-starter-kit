use std::time::{SystemTime, UNIX_EPOCH};

use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::dashboard;

const CONFIRMED_AT: &str = "auth.password_confirmed_at";

/// How long a password confirmation lasts (three hours, as in Laravel).
pub const TIMEOUT_SECONDS: i64 = 10800;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[allow(dead_code)]
    #[validate(required, current_password)]
    password: Password,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

pub async fn create() -> Page {
    inertia::render("auth/confirm-password", ())
}

pub async fn store(form: ValidRequest<ConfirmPassword>) -> laravel::Result<Redirect> {
    form.request().session()?.put(CONFIRMED_AT, now());

    Ok(Redirect::intended(dashboard::show, ()))
}

/// Whether the user confirmed their password in the last three hours.
pub fn recently_confirmed(request: &Request) -> bool {
    request
        .session()
        .ok()
        .and_then(|session| session.get::<i64>(CONFIRMED_AT))
        .is_some_and(|confirmed_at| now() - confirmed_at < TIMEOUT_SECONDS)
}

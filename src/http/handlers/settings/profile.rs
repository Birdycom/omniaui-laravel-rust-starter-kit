use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[allow(dead_code)]
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/profile", props! { mustVerifyEmail => true })
}

pub async fn redirect() -> Redirect {
    Redirect::to("/settings/profile")
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if user.email == form.email {
        update!(user { name: &form.name }).await?;
    } else {
        // A new address has to be verified again.
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None::<Timestamp>
        })
        .await?;
        verification.send_link(&user).await?;
    }

    inertia::flash("toast", json!({ "type": "success", "message": "Profile updated." }))?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;
    user.delete().await?;

    Ok(Redirect::to("/"))
}

use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{
    password_confirmation, password_reset_links, password_resets, registrations, sessions, verification,
};
use crate::http::handlers::settings::{appearance, password, profile};
use crate::http::handlers::{dashboard, welcome};
use crate::http::middleware::require_password;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);

        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/verify-email", verification::notice);
        route
            .post("/email/verification-notification", verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/user/confirm-password", password_confirmation::create);
        route
            .post("/user/confirm-password", password_confirmation::store)
            .middleware(Throttle::per_minute(6).bucket("password-confirm"));

        route.get("/settings", profile::redirect);
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            route.delete("/settings/profile", profile::destroy);
            route
                .get("/settings/security", password::edit)
                .middleware(require_password);
            route
                .put("/settings/password", password::update)
                .middleware(Throttle::per_minute(6).bucket("password-update"));
            route.get("/settings/appearance", appearance::edit);
        });

    route.fallback(async || laravel::abort(404));
}

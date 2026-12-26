use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, force_https};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            // A reverse proxy on the same machine (Laravel Herd, nginx) terminates HTTPS: trust its X-Forwarded-*
            // headers so redirects and links keep https://. List your load balancer here in production, or
            // `force_https` sees every request as plain HTTP and redirects without end.
            middleware.trust_proxies(["127.0.0.1", "::1"]);
            if config.app.env.is_production() {
                middleware.prepend(force_https);
            }
            // The frontend writes these two cookies itself, without encryption.
            middleware.replace(EncryptCookies::except(["appearance", "sidebar_state"]));
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

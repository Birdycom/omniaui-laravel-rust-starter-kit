use laravel::testing::prelude::*;

const HSTS: &str = "strict-transport-security";

/// Without `refresh_database`, which refuses to run in production; these routes need no tables.
fn production() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_URL", "http://example.com"),
            ("CACHE_STORE", "memory"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("INERTIA_SSR", "false"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .create()
}

#[laravel::test(app = production)]
async fn production_redirects_http_to_https(app: Application) {
    app.get("/login?a=1")
        .await
        .assert_status(301)
        .assert_header("location", "https://example.com/login?a=1");
}

#[laravel::test(app = production)]
async fn production_keeps_the_method_of_a_post(app: Application) {
    app.post("/login")
        .form([("email", "info@company1.example")])
        .await
        .assert_status(308);
}

#[laravel::test(app = production)]
async fn production_serves_https_behind_a_proxy_with_hsts(app: Application) {
    app.get("/login")
        .header("x-forwarded-proto", "https")
        .await
        .assert_ok()
        .assert_header(HSTS, "max-age=31536000");
}

#[laravel::test(app = production)]
async fn production_health_route_stays_on_http(app: Application) {
    app.get("/up").await.assert_ok();
}

#[laravel::test]
async fn http_stays_possible_outside_production(app: Application) {
    app.get("/login").await.assert_ok().assert_header_missing(HSTS);
}

use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

/// Sends every visitor to HTTPS and tells browsers to remember it for a year. `app.rs` registers it in production only.
#[middleware]
pub async fn force_https(request: Request, next: Next) -> Response {
    // Load balancers check the health route over plain HTTP.
    if request.path() == "/up" {
        return next.run(request).await;
    }

    if !request.is_secure() {
        // 308 keeps the method and the body.
        let status = if matches!(*request.method(), Method::GET | Method::HEAD) {
            301
        } else {
            308
        };
        let url = request.full_url().replacen("http://", "https://", 1);

        return Redirect::to(url).status(status).into_response();
    }

    next.run(request)
        .await
        .with_header("strict-transport-security", "max-age=31536000")
}

mod handle_inertia_requests;
mod https;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::password_confirmation;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use https::force_https;

/// Sends users who haven't confirmed their password in the last three hours to the confirm page first.
#[middleware]
pub async fn require_password(request: Request, next: Next) -> Response {
    if password_confirmation::recently_confirmed(&request) {
        return next.run(request).await;
    }

    if let Ok(session) = request.session() {
        session.put("url.intended", request.full_url());
    }

    Redirect::to("/user/confirm-password").into_response()
}

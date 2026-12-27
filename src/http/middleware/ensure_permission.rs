use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Rejects any authenticated request when the user lacks the required permission.
/// Business owners and `super_admin` role holders pass automatically via `User::has_permission`.
#[middleware]
pub async fn ensure_permission(
    auth: Auth<User>,
    request: Request,
    next: Next,
    permission: &'static str,
) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;

    laravel::abort_unless(user.has_permission(permission).await?, 403)?;

    Ok(next.run(request).await)
}

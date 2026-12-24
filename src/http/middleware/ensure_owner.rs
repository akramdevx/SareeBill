use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Rejects any authenticated request that does not belong to the business owner.
#[middleware]
pub async fn ensure_owner(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;

    laravel::abort_if(!user.is_business_owner(), 403)?;

    Ok(next.run(request).await)
}

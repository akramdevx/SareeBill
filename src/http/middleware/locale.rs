use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::lang;
use laravel::prelude::*;

use crate::models::{Setting, User};

pub const DEFAULT_LOCALE: &str = "ar";
pub const SUPPORTED_LOCALES: &[&str] = &["en", "ar"];

pub fn is_supported(value: &str) -> bool {
    SUPPORTED_LOCALES.contains(&value)
}

/// Applies the request locale: the authenticated owner reads `settings.locale`, while guests (and
/// non-owner accounts) use the session `locale`, defaulting to Arabic.
#[middleware]
pub async fn locale(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let chosen = if auth.user().await?.is_some_and(|user| user.is_business_owner()) {
        Setting::find(1)
            .await?
            .map(|settings| settings.locale)
            .filter(|value| is_supported(value))
    } else {
        request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("locale"))
            .filter(|value| is_supported(value))
    };

    lang::set_locale(chosen.unwrap_or_else(|| DEFAULT_LOCALE.to_owned()));

    Ok(next.run(request).await)
}

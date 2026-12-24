use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::middleware::is_supported;
use crate::models::{Setting, User};

#[laravel::input]
#[validate(anyone)]
pub struct SwitchLocale {
    #[validate(required)]
    locale: String,
}

/// Persists the selected locale: `settings.locale` for the authenticated owner, or the session
/// for guests and non-owner accounts.
pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<SwitchLocale>,
) -> laravel::Result<Redirect> {
    let next = form.locale.trim().to_ascii_lowercase();

    if !is_supported(&next) {
        invalid!(locale => laravel::lang::get!("The selected locale is invalid."));
    }

    if auth.user().await?.is_some_and(|user| user.is_business_owner()) {
        let mut settings = Setting::current().await?;

        update!(settings { locale: &next }).await?;
    } else {
        session.put("locale", &next);
    }

    Ok(Redirect::back())
}

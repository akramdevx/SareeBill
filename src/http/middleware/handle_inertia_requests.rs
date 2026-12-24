use laravel::inertia::{self, Props, props};
use laravel::lang;
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let current_locale = lang::locale();
        let dir = if current_locale == "ar" { "rtl" } else { "ltr" };
        let user = match request.user::<User>().await? {
            Some(user) => {
                let roles = user.role_names().await.unwrap_or_default();
                let permissions = user.permission_names().await.unwrap_or_default();
                Some(serde_json::json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "is_owner": user.is_business_owner(),
                    "roles": roles,
                    "permissions": permissions,
                }))
            }
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            locale => current_locale,
            dir => dir,
            auth => props! {
                user => user,
            },
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

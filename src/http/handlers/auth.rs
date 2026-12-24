use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::lang;
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::invalid;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, min_length(12), max_length(72), confirmed)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

pub async fn show_profile(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "auth/Profile",
        props! {
            user => serde_json::json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "is_owner": user.is_business_owner(),
            }),
        },
    )
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let taken = User::query()
        .filter(User::email.eq(&form.email) & User::id.ne(user.id))
        .exists()
        .await?;

    if taken {
        invalid!(email => lang::get!("The email has already been taken."));
    }

    update!(user {
        name: &form.name,
        email: &form.email,
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Profile updated.")))
}

pub async fn update_password(
    auth: Auth<User>,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", lang::get!("Password updated.")))
}

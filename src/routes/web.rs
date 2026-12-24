use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, locale, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.post("/locale", locale::store);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/profile", auth::show_profile);
        route.put("/profile", auth::update_profile);
        route.put("/profile/password", auth::update_password);
    });

    route.fallback(async || laravel::abort(404));
}

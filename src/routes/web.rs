use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    auth, currencies, customers, dashboard, exchange_rates, invoice_actions, invoices, locale,
    payments, products, quick_create, reports, roles, search, settings, users,
};
use crate::http::middleware::ensure_owner;

pub fn routes(route: &mut Router) {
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

    route.middleware((Authenticate, ensure_owner)).group(|route| {
        route.get("/", dashboard::show);
        route.redirect("/dashboard", "/");
        route.get("/search", search::index);

        // Customers
        route.get("/customers", customers::index);
        route.get("/customers/create", customers::create);
        route.post("/customers", customers::store);
        route.post("/customers/quick", quick_create::customer);
        route.get("/customers/{customer}/edit", customers::edit);
        route.put("/customers/{customer}", customers::update);

        // Products & Services
        route.get("/products", products::index);
        route.get("/products/create", products::create);
        route.post("/products", products::store);
        route.post("/products/quick", quick_create::product);
        route.get("/products/{product}/edit", products::edit);
        route.put("/products/{product}", products::update);

        // Invoices
        route.get("/invoices", invoices::index);
        route.get("/invoices/create", invoices::create);
        route.post("/invoices", invoices::store);
        route.get("/invoices/{invoice}", invoices::show);
        route.get("/invoices/{invoice}/edit", invoices::edit);
        route.put("/invoices/{invoice}", invoices::update);

        // Invoice lifecycle actions & document rendering
        route.post("/invoices/{invoice}/issue", invoice_actions::issue);
        route.post("/invoices/{invoice}/duplicate", invoice_actions::duplicate);
        route.post("/invoices/{invoice}/cancel", invoice_actions::cancel);
        route.post("/invoices/{invoice}/payments", invoice_actions::pay);
        route.get("/invoices/{invoice}/preview", invoice_actions::preview);
        route
            .get("/invoices/{invoice}/pdf", invoice_actions::pdf)
            .middleware(Throttle::per_minute(12));

        // Payments
        route.get("/payments", payments::index);
        route.post("/payments/{payment}/reverse", payments::reverse);

        // Reports
        route.get("/reports", reports::index);
        route.get("/reports.csv", reports::csv);

        // Users
        route.get("/users", users::index);
        route.get("/users/create", users::create);
        route.post("/users", users::store);
        route.get("/users/{user}/edit", users::edit);
        route.put("/users/{user}", users::update);
        route.delete("/users/{user}", users::destroy);

        // Roles & Permissions (Shield)
        route.get("/roles", roles::index);
        route.get("/roles/create", roles::create);
        route.post("/roles", roles::store);
        route.get("/roles/{role}/edit", roles::edit);
        route.put("/roles/{role}", roles::update);
        route.delete("/roles/{role}", roles::destroy);

        // Currencies
        route.get("/currencies", currencies::index);
        route.get("/currencies/create", currencies::create);
        route.post("/currencies", currencies::store);
        route.get("/currencies/{currency}/edit", currencies::edit);
        route.put("/currencies/{currency}", currencies::update);
        route.post("/currencies/{currency}/default", currencies::make_default);
        route.delete("/currencies/{currency}", currencies::destroy);

        // Exchange Rates & Conversion
        route.get("/exchange-rates", exchange_rates::index);
        route.post("/exchange-rates", exchange_rates::store);
        route.delete("/exchange-rates/{exchange_rate}", exchange_rates::destroy);

        // Settings
        route.get("/settings", settings::edit);
        route.put("/settings", settings::update);
    });

    route.fallback(async || laravel::abort(404));
}

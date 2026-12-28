use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    auth, currencies, customers, dashboard, exchange_rates, invoice_actions, invoices, locale, payments, products,
    quick_create, reports, roles, search, settings, users,
};
use crate::http::middleware::ensure_permission;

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

    route.middleware(Authenticate).group(|route| {
        route
            .get("/", dashboard::show)
            .middleware(ensure_permission("view_dashboard"));
        route
            .redirect("/dashboard", "/")
            .middleware(ensure_permission("view_dashboard"));
        route.get("/search", search::index);

        // Customers
        route
            .get("/customers", customers::index)
            .middleware(ensure_permission("view_any_customer"));
        route
            .get("/customers/create", customers::create)
            .middleware(ensure_permission("create_customer"));
        route
            .post("/customers", customers::store)
            .middleware(ensure_permission("create_customer"));
        route
            .post("/customers/quick", quick_create::customer)
            .middleware(ensure_permission("create_customer"));
        route
            .get("/customers/{customer}/edit", customers::edit)
            .middleware(ensure_permission("update_customer"));
        route
            .put("/customers/{customer}", customers::update)
            .middleware(ensure_permission("update_customer"));

        // Products & Services
        route
            .get("/products", products::index)
            .middleware(ensure_permission("view_any_product"));
        route
            .get("/products/create", products::create)
            .middleware(ensure_permission("create_product"));
        route
            .post("/products", products::store)
            .middleware(ensure_permission("create_product"));
        route
            .post("/products/quick", quick_create::product)
            .middleware(ensure_permission("create_product"));
        route
            .get("/products/{product}/edit", products::edit)
            .middleware(ensure_permission("update_product"));
        route
            .put("/products/{product}", products::update)
            .middleware(ensure_permission("update_product"));

        // Invoices
        route.get("/invoices/customer-options", invoices::customers);
        route
            .get("/invoices", invoices::index)
            .middleware(ensure_permission("view_any_invoice"));
        route
            .get("/invoices/create", invoices::create)
            .middleware(ensure_permission("create_invoice"));
        route
            .post("/invoices", invoices::store)
            .middleware(ensure_permission("create_invoice"));
        route
            .get("/invoices/{invoice}", invoices::show)
            .middleware(ensure_permission("view_invoice"));
        route
            .get("/invoices/{invoice}/edit", invoices::edit)
            .middleware(ensure_permission("update_invoice"));
        route
            .put("/invoices/{invoice}", invoices::update)
            .middleware(ensure_permission("update_invoice"));

        // Invoice lifecycle actions & document rendering
        route
            .post("/invoices/{invoice}/issue", invoice_actions::issue)
            .middleware(ensure_permission("issue_invoice"));
        route
            .post("/invoices/{invoice}/duplicate", invoice_actions::duplicate)
            .middleware(ensure_permission("duplicate_invoice"));
        route
            .post("/invoices/{invoice}/cancel", invoice_actions::cancel)
            .middleware(ensure_permission("cancel_invoice"));
        route
            .post("/invoices/{invoice}/payments", invoice_actions::pay)
            .middleware(ensure_permission("pay_invoice"));
        route
            .get("/invoices/{invoice}/preview", invoice_actions::preview)
            .middleware(ensure_permission("view_invoice"));
        route
            .get("/invoices/{invoice}/pdf", invoice_actions::pdf)
            .middleware((ensure_permission("view_invoice"), Throttle::per_minute(12)));

        // Payments
        route
            .get("/payments", payments::index)
            .middleware(ensure_permission("view_any_payment"));
        route
            .post("/payments/{payment}/reverse", payments::reverse)
            .middleware(ensure_permission("reverse_payment"));

        // Reports
        route
            .get("/reports", reports::index)
            .middleware(ensure_permission("view_reports"));
        route
            .get("/reports.csv", reports::csv)
            .middleware(ensure_permission("export_reports"));

        // Users
        route
            .get("/users", users::index)
            .middleware(ensure_permission("view_any_user"));
        route
            .get("/users/create", users::create)
            .middleware(ensure_permission("create_user"));
        route
            .post("/users", users::store)
            .middleware(ensure_permission("create_user"));
        route
            .get("/users/{user}/edit", users::edit)
            .middleware(ensure_permission("update_user"));
        route
            .put("/users/{user}", users::update)
            .middleware(ensure_permission("update_user"));
        route
            .delete("/users/{user}", users::destroy)
            .middleware(ensure_permission("delete_user"));

        // Roles & Permissions (Shield)
        route
            .get("/roles", roles::index)
            .middleware(ensure_permission("view_any_role"));
        route
            .get("/roles/create", roles::create)
            .middleware(ensure_permission("create_role"));
        route
            .post("/roles", roles::store)
            .middleware(ensure_permission("create_role"));
        route
            .get("/roles/{role}/edit", roles::edit)
            .middleware(ensure_permission("update_role"));
        route
            .put("/roles/{role}", roles::update)
            .middleware(ensure_permission("update_role"));
        route
            .delete("/roles/{role}", roles::destroy)
            .middleware(ensure_permission("delete_role"));

        // Currencies
        route
            .get("/currencies", currencies::index)
            .middleware(ensure_permission("manage_settings"));
        route
            .get("/currencies/create", currencies::create)
            .middleware(ensure_permission("manage_settings"));
        route
            .post("/currencies", currencies::store)
            .middleware(ensure_permission("manage_settings"));
        route
            .get("/currencies/{currency}/edit", currencies::edit)
            .middleware(ensure_permission("manage_settings"));
        route
            .put("/currencies/{currency}", currencies::update)
            .middleware(ensure_permission("manage_settings"));
        route
            .post("/currencies/{currency}/default", currencies::make_default)
            .middleware(ensure_permission("manage_settings"));
        route
            .delete("/currencies/{currency}", currencies::destroy)
            .middleware(ensure_permission("manage_settings"));

        // Exchange Rates & Conversion
        route
            .get("/exchange-rates", exchange_rates::index)
            .middleware(ensure_permission("manage_settings"));
        route
            .post("/exchange-rates", exchange_rates::store)
            .middleware(ensure_permission("manage_settings"));
        route
            .delete("/exchange-rates/{exchange_rate}", exchange_rates::destroy)
            .middleware(ensure_permission("manage_settings"));

        // Settings
        route
            .get("/settings", settings::edit)
            .middleware(ensure_permission("manage_settings"));
        route
            .put("/settings", settings::update)
            .middleware(ensure_permission("manage_settings"));
    });

    route.fallback(async || laravel::abort(404));
}

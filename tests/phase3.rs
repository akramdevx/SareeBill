use app::models::{Customer, Invoice, Payment, Product, Role, Setting, User};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::today;

#[laravel::test]
async fn non_owner_staff_cannot_access_owner_routes(app: Application) {
    let staff = User::factory().create().await.unwrap();

    app.get("/").await.assert_redirect_to("/login");
    app.get("/customers").await.assert_redirect_to("/login");

    for path in [
        "/",
        "/dashboard",
        "/customers",
        "/products",
        "/invoices",
        "/invoices/customer-options",
        "/payments",
        "/reports",
        "/reports.csv",
        "/users",
        "/settings",
    ] {
        app.get(path).acting_as(&staff).await.assert_forbidden();
    }
}

#[laravel::test]
async fn dashboard_and_reports_render_with_seeded_ledger(app: Application) {
    seeders::database().await.unwrap();
    let owner = User::first_where(User::is_owner.eq(Some(true))).await.unwrap().unwrap();

    app.get("/").acting_as(&owner).await.assert_ok();
    app.get("/dashboard").acting_as(&owner).await.assert_redirect_to("/");
    app.get("/reports?type=sales").acting_as(&owner).await.assert_ok();
    app.get("/reports?type=balances").acting_as(&owner).await.assert_ok();
    app.get("/reports?type=payments").acting_as(&owner).await.assert_ok();

    let csv = app.get("/reports.csv?type=sales").acting_as(&owner).await;
    csv.assert_ok();
    assert!(csv.text().starts_with('\u{feff}'));
    assert!(csv.header("content-type").unwrap_or_default().contains("text/csv"));

    app.get("/reports.csv?type=unknown")
        .acting_as(&owner)
        .await
        .assert_redirect_to("/reports");
}

#[laravel::test]
async fn report_totals_respect_currency_dates_and_reversed_payments(app: Application) {
    seeders::database().await.unwrap();
    let owner = User::first_where(User::is_owner.eq(Some(true))).await.unwrap().unwrap();

    for (kind, count, total, balance) in [
        ("sales", 2, "52,500 YER", "31,500 YER"),
        ("paid", 1, "21,000 YER", "0 YER"),
        ("open", 1, "31,500 YER", "31,500 YER"),
        ("balances", 1, "0 YER", "31,500 YER"),
        ("payments", 1, "21,000 YER", "0 YER"),
    ] {
        app.get(&format!("/reports?type={kind}&currency=YER"))
            .acting_as(&owner)
            .await
            .assert_inertia()
            .equals("totals.by_currency.0.count", count)
            .equals("totals.by_currency.0.total_formatted", total)
            .equals("totals.by_currency.0.balance_formatted", balance);
    }

    app.get(&format!("/reports?type=sales&currency=YER&from={}", today()))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("totals.by_currency", json!([]));

    let payment = Payment::first_where(Payment::amount.eq(21_000_i64))
        .await
        .unwrap()
        .unwrap();
    app::billing::actions::reverse(payment.id, "Test reversal")
        .await
        .unwrap();
    app.get("/reports?type=payments&currency=YER")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("totals.by_currency", json!([]));
}

#[laravel::test]
async fn invoice_customer_lookup_is_bounded_and_searches_all_customers(app: Application) {
    let owner = User::factory().owner().create().await.unwrap();
    for n in 1..=31 {
        create!(Customer {
            name: format!("Customer {n:02}")
        })
        .await
        .unwrap();
    }

    app.get("/invoices/customer-options")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_count(30);
    app.get("/invoices/customer-options?q=customer%2031")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.name", "Customer 31");
    app.get("/invoices?search=customer").acting_as(&owner).await.assert_ok();
}

#[laravel::test]
async fn customers_and_products_crud_work(app: Application) {
    let owner = User::factory().owner().create().await.unwrap();

    let customer_resp = app
        .post("/customers")
        .acting_as(&owner)
        .json(json!({
            "name": "Acme Corp",
            "email": "billing@acme.example",
            "phone": "+1 555 0100",
        }))
        .await;
    customer_resp.assert_redirect();

    let customer = Customer::first_where(Customer::name.eq("Acme Corp"))
        .await
        .unwrap()
        .unwrap();

    app.get("/customers").acting_as(&owner).await.assert_ok();
    app.get(format!("/customers/{}/edit", customer.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    app.put(format!("/customers/{}", customer.id))
        .acting_as(&owner)
        .json(json!({
            "name": "Acme Corporation",
            "email": "ap@acme.example",
        }))
        .await
        .assert_redirect();
    assert_eq!(
        Customer::find_or_fail(customer.id).await.unwrap().name,
        "Acme Corporation"
    );

    app.post("/products")
        .acting_as(&owner)
        .json(json!({
            "name": "Bad Price",
            "type": "service",
            "unit": "hr",
            "price": "-5",
            "active": true,
        }))
        .await
        .assert_invalid(&["price"]);

    app.post("/products")
        .acting_as(&owner)
        .json(json!({
            "name": "Design Retainer",
            "sku": "DES-1",
            "type": "service",
            "unit": "hr",
            "currency": "USD",
            "price": "125.50",
            "active": true,
        }))
        .await
        .assert_redirect();

    let product = Product::first_where(Product::sku.eq("DES-1")).await.unwrap().unwrap();
    assert_eq!(product.price, 12_550);

    app.get("/products?type=service&active=true")
        .acting_as(&owner)
        .await
        .assert_ok();
    app.get(format!("/products/{}/edit", product.id))
        .acting_as(&owner)
        .await
        .assert_ok();
}

#[laravel::test]
async fn invoice_lifecycle_preview_payment_and_reversal_work(app: Application) {
    let owner = User::factory().owner().create().await.unwrap();
    let customer = create!(Customer { name: "Test Buyer" }).await.unwrap();
    let day = today().to_string();

    // Create draft invoice
    let create_resp = app
        .post("/invoices")
        .acting_as(&owner)
        .json(json!({
            "token": laravel::str::uuid().to_string(),
            "currency": "USD",
            "customer_id": customer.id,
            "issue_date": day,
            "discount_type": "fixed",
            "discount_value": "0",
            "tax_rate": "0",
            "items": [{
                "description": "Consulting",
                "unit": "hr",
                "quantity": "2",
                "price": "50.00",
            }],
            "issue": false,
        }))
        .await;
    create_resp.assert_redirect();

    let draft = Invoice::query().first().await.unwrap().unwrap();
    assert!(draft.number.is_none());

    app.get(format!("/invoices/{}/edit", draft.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    // Issue draft
    app.post(format!("/invoices/{}/issue", draft.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_redirect_to(format!("/invoices/{}", draft.id));

    let issued = Invoice::find_or_fail(draft.id).await.unwrap();
    assert!(issued.number.is_some());

    // Issued invoice edit redirects to show page
    app.get(format!("/invoices/{}/edit", issued.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to(format!("/invoices/{}", issued.id));

    // Preview HTML in A4 (en) and 80mm receipt (ar)
    let a4 = app
        .get(format!("/invoices/{}/preview?paper=a4&lang=en", issued.id))
        .acting_as(&owner)
        .await;
    a4.assert_ok();
    assert!(a4.text().contains("dir=\"ltr\""));
    assert!(a4.text().contains("Consulting"));

    let receipt = app
        .get(format!("/invoices/{}/preview?paper=80&lang=ar", issued.id))
        .acting_as(&owner)
        .await;
    receipt.assert_ok();
    assert!(receipt.text().contains("dir=\"rtl\""));
    assert!(receipt.text().contains("fitReceipt"));

    // Duplicate invoice creates a new draft
    app.post(format!("/invoices/{}/duplicate", issued.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_redirect();
    assert_eq!(Invoice::query().count().await.unwrap(), 2);

    // Record partial payment, then reverse it
    app.post(format!("/invoices/{}/payments", issued.id))
        .acting_as(&owner)
        .json(json!({
            "token": laravel::str::uuid().to_string(),
            "amount": "40.00",
            "date": day,
            "method": "cash",
        }))
        .await
        .assert_redirect_to(format!("/invoices/{}", issued.id));

    let payment = Payment::query().first().await.unwrap().unwrap();
    assert_eq!(payment.amount, 4000);

    app.get("/payments?method=cash").acting_as(&owner).await.assert_ok();

    app.post(format!("/payments/{}/reverse", payment.id))
        .acting_as(&owner)
        .json(json!({ "reason": "Entered in error" }))
        .await
        .assert_redirect();
    assert!(Payment::find_or_fail(payment.id).await.unwrap().reversed_at.is_some());

    // Now that collected == 0, invoice can be cancelled
    app.post(format!("/invoices/{}/cancel", issued.id))
        .acting_as(&owner)
        .json(json!({ "reason": "Client cancelled" }))
        .await
        .assert_redirect_to(format!("/invoices/{}", issued.id));
    assert!(Invoice::find_or_fail(issued.id).await.unwrap().cancelled_at.is_some());
}

#[laravel::test]
async fn users_crud_protects_owner_and_settings_locks_currency(app: Application) {
    let owner = User::factory().owner().create().await.unwrap();
    let role = create!(Role {
        name: "accountant",
        guard_name: "web",
    })
    .await
    .unwrap();

    // Cannot delete owner
    app.delete(format!("/users/{}", owner.id))
        .acting_as(&owner)
        .await
        .assert_forbidden();

    // Create staff user with role and delete them
    app.post("/users")
        .acting_as(&owner)
        .json(json!({
            "name": "Staff One",
            "email": "staff@example.com",
            "password": "strong-password-123",
            "roles": [role.id],
        }))
        .await
        .assert_redirect();

    let staff = User::first_where(User::email.eq("staff@example.com"))
        .await
        .unwrap()
        .unwrap();

    app.get("/users").acting_as(&owner).await.assert_ok();
    app.get(format!("/users/{}/edit", staff.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    app.delete(format!("/users/{}", staff.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/users");
    assert!(User::find(staff.id).await.unwrap().is_none());

    // Settings update succeeds before any products/invoices exist
    app.put("/settings")
        .acting_as(&owner)
        .json(json!({
            "name": "SareeBill Studio",
            "currency": "SAR",
            "format": "before",
            "locale": "en",
            "prefix": "SB-",
            "tax_rate": "10.00",
        }))
        .await
        .assert_redirect_to("/settings");

    let updated = Setting::current().await.unwrap();
    assert_eq!(updated.currency, "SAR");
    assert_eq!(updated.tax_rate, 1000);

    // Default currency can still change after a product exists (multi-currency mode)
    create!(Product {
        name: "Multi-currency Item",
        kind: "service",
        unit: "pc",
        price: 1000,
    })
    .await
    .unwrap();

    app.put("/settings")
        .acting_as(&owner)
        .json(json!({
            "name": "SareeBill Studio",
            "currency": "USD",
            "format": "before",
            "locale": "en",
            "prefix": "SB-",
            "tax_rate": "10.00",
        }))
        .await
        .assert_redirect_to("/settings");
    assert_eq!(Setting::current().await.unwrap().currency, "USD");

    // Unknown currency is rejected
    app.put("/settings")
        .acting_as(&owner)
        .json(json!({
            "name": "SareeBill Studio",
            "currency": "XYZ",
            "format": "before",
            "locale": "en",
            "prefix": "SB-",
            "tax_rate": "10.00",
        }))
        .await
        .assert_invalid(&["currency"]);
}

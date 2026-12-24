use app::console::owner::create_owner;
use app::models::{Customer, Invoice, OwnerPolicy, Payment, Product, Setting, User};
use app::seeders;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_redirect_to_login_and_can_sign_in_and_out(app: Application) {
    let user = create!(User::factory() {
        name: "Owner",
        email: "owner@example.com",
        password: "secret-password-123",
        is_owner: Some(true),
    })
    .await
    .unwrap();

    app.get("/profile").await.assert_redirect_to("/login");
    app.get("/login").await.assert_ok();

    app.post("/login")
        .json(json!({ "email": "owner@example.com", "password": "wrong-password" }))
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    let login = app
        .post("/login")
        .json(json!({ "email": "OWNER@example.com", "password": "secret-password-123" }))
        .await;
    login.assert_redirect_to("/").assert_authenticated_as(&user);

    app.get("/profile").with_cookies_from(&login).await.assert_ok();

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn authenticated_user_can_update_profile_and_password(app: Application) {
    let user = create!(User::factory() {
        name: "Initial Name",
        email: "initial@example.com",
        password: "old-password-1234",
        is_owner: Some(true),
    })
    .await
    .unwrap();

    create!(User::factory() {
        email: "taken@example.com",
    })
    .await
    .unwrap();

    app.put("/profile")
        .acting_as(&user)
        .json(json!({ "name": "Dup", "email": "taken@example.com" }))
        .await
        .assert_invalid(&["email"]);

    app.put("/profile")
        .acting_as(&user)
        .json(json!({ "name": "Updated Name", "email": "updated@example.com" }))
        .await
        .assert_redirect();

    let reloaded = User::find_or_fail(user.id).await.unwrap();
    assert_eq!(reloaded.name, "Updated Name");
    assert_eq!(reloaded.email, "updated@example.com");

    app.put("/profile/password")
        .acting_as(&user)
        .json(json!({
            "current_password": "wrong-password",
            "password": "new-password-12345",
            "password_confirmation": "new-password-12345",
        }))
        .await
        .assert_invalid(&["current_password"]);

    app.put("/profile/password")
        .acting_as(&user)
        .json(json!({
            "current_password": "old-password-1234",
            "password": "new-password-12345",
            "password_confirmation": "new-password-12345",
        }))
        .await
        .assert_redirect();
}

#[laravel::test]
async fn owner_policy_allows_only_owner_and_never_deletes(_app: Application) {
    let owner = User::factory().owner().create().await.unwrap();
    let staff = User::factory().create().await.unwrap();

    assert!(owner.can(OwnerPolicy::view_any, ()).await.unwrap());
    assert!(owner.can(OwnerPolicy::view, ()).await.unwrap());
    assert!(owner.can(OwnerPolicy::create, ()).await.unwrap());
    assert!(owner.can(OwnerPolicy::update, ()).await.unwrap());
    assert!(owner.can(OwnerPolicy::manage, ()).await.unwrap());
    assert!(!owner.can(OwnerPolicy::delete, ()).await.unwrap());
    assert!(!owner.can(OwnerPolicy::delete_any, ()).await.unwrap());

    assert!(!staff.can(OwnerPolicy::view_any, ()).await.unwrap());
    assert!(!staff.can(OwnerPolicy::view, ()).await.unwrap());
    assert!(!staff.can(OwnerPolicy::create, ()).await.unwrap());
    assert!(!staff.can(OwnerPolicy::update, ()).await.unwrap());
    assert!(!staff.can(OwnerPolicy::manage, ()).await.unwrap());
    assert!(!staff.can(OwnerPolicy::delete, ()).await.unwrap());
    assert!(!staff.can(OwnerPolicy::delete_any, ()).await.unwrap());
}

#[laravel::test]
async fn locale_switches_session_for_guests_and_settings_for_owner(app: Application) {
    let owner = User::factory().owner().create().await.unwrap();

    app.post("/locale")
        .json(json!({ "locale": "fr" }))
        .await
        .assert_invalid(&["locale"]);

    // Guest switching locale stores in session without mutating settings.
    let before = Setting::current().await.unwrap();
    app.post("/locale")
        .json(json!({ "locale": "en" }))
        .await
        .assert_redirect();
    let after_guest = Setting::current().await.unwrap();
    assert_eq!(after_guest.locale, before.locale);

    // Owner switching locale persists to settings.locale.
    app.post("/locale")
        .acting_as(&owner)
        .json(json!({ "locale": "en" }))
        .await
        .assert_redirect();
    let after_owner = Setting::current().await.unwrap();
    assert_eq!(after_owner.locale, "en");

    app.post("/locale")
        .acting_as(&owner)
        .json(json!({ "locale": "ar" }))
        .await
        .assert_redirect();
    let restored = Setting::current().await.unwrap();
    assert_eq!(restored.locale, "ar");
}

#[laravel::test]
async fn create_owner_enforces_validation_and_single_owner(_app: Application) {
    assert!(create_owner("", "a@b.com", "strong-password-1").await.is_err());
    assert!(create_owner("Owner", "invalid", "strong-password-1").await.is_err());
    assert!(create_owner("Owner", "a@b.com", "short").await.is_err());

    let owner = create_owner("Owner One", "OWNER@Example.COM", "strong-password-1")
        .await
        .unwrap();
    assert_eq!(owner.email, "owner@example.com");
    assert!(owner.is_business_owner());

    assert!(
        create_owner("Owner Two", "two@example.com", "strong-password-2")
            .await
            .is_err()
    );
}

#[laravel::test]
async fn demo_seeder_populates_ledger_and_refuses_second_run(_app: Application) {
    seeders::database().await.unwrap();

    assert_eq!(
        User::query()
            .filter(User::is_owner.eq(Some(true)))
            .count()
            .await
            .unwrap(),
        1
    );
    assert_eq!(Customer::query().count().await.unwrap(), 5);
    assert_eq!(Product::query().count().await.unwrap(), 5);
    assert_eq!(Invoice::query().count().await.unwrap(), 5);
    assert_eq!(Payment::query().count().await.unwrap(), 2);

    let issued = Invoice::query()
        .filter(Invoice::number.is_not_null())
        .count()
        .await
        .unwrap();
    assert_eq!(issued, 4);

    assert!(seeders::database().await.is_err());
}

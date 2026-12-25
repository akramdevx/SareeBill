use app::models::{
    DEFAULT_GUARD, Permission, Role, SUPER_ADMIN_ROLE, USER_MORPH, User, all_permission_names,
    sync_shield_permissions,
};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn shield_sync_creates_permissions_and_super_admin_idempotently(_app: Application) {
    let created = sync_shield_permissions().await.unwrap();
    let expected = all_permission_names().len();
    assert_eq!(created, expected);

    // Running again creates nothing new.
    let second = sync_shield_permissions().await.unwrap();
    assert_eq!(second, 0);

    let super_admin = Role::first_where(
        Role::name.eq(SUPER_ADMIN_ROLE) & Role::guard_name.eq(DEFAULT_GUARD),
    )
    .await
    .unwrap()
    .expect("super_admin role should exist");

    let role_id = super_admin.id;
    let count = db::query!(
        "SELECT COUNT(*)::bigint FROM role_has_permissions WHERE role_id = {role_id}"
    )
    .scalar::<i64>()
    .await
    .unwrap()
    .unwrap_or(0);
    assert_eq!(count as usize, expected);
}

#[laravel::test]
async fn owner_can_crud_roles_and_sync_permissions(app: Application) {
    let owner = User::factory().owner().create().await.unwrap();
    sync_shield_permissions().await.unwrap();

    let view_invoices = Permission::first_where(Permission::name.eq("view_any_invoice"))
        .await
        .unwrap()
        .unwrap();
    let create_invoices = Permission::first_where(Permission::name.eq("create_invoice"))
        .await
        .unwrap()
        .unwrap();

    app.get("/roles").acting_as(&owner).await.assert_ok();
    app.get("/roles/create").acting_as(&owner).await.assert_ok();

    app.post("/roles")
        .acting_as(&owner)
        .json(json!({
            "name": "accountant",
            "permissions": [view_invoices.id, create_invoices.id],
        }))
        .await
        .assert_redirect();

    // Duplicate role name is rejected.
    app.post("/roles")
        .acting_as(&owner)
        .json(json!({
            "name": "accountant",
            "permissions": [],
        }))
        .await
        .assert_invalid(&["name"]);

    let role = Role::first_where(Role::name.eq("accountant"))
        .await
        .unwrap()
        .unwrap();

    app.get(&format!("/roles/{}/edit", role.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    // Assign role to a staff user and verify permission checks.
    let staff = User::factory().create().await.unwrap();
    let role_id = role.id;
    let user_id = staff.id;
    db::query!(
        "INSERT INTO model_has_roles (role_id, model_type, model_id) VALUES ({role_id}, {USER_MORPH}, {user_id})"
    )
    .insert()
    .await
    .unwrap();

    assert!(staff.has_role("accountant").await.unwrap());
    assert!(staff.has_permission("view_any_invoice").await.unwrap());
    assert!(staff.has_permission("create_invoice").await.unwrap());
    assert!(!staff.has_permission("manage_settings").await.unwrap());

    // Update role permissions to only view_any_invoice.
    app.put(&format!("/roles/{}", role.id))
        .acting_as(&owner)
        .json(json!({
            "name": "billing_viewer",
            "permissions": [view_invoices.id],
        }))
        .await
        .assert_redirect();

    assert!(staff.has_permission("view_any_invoice").await.unwrap());
    assert!(!staff.has_permission("create_invoice").await.unwrap());

    // Delete custom role.
    app.delete(&format!("/roles/{}", role.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/roles");

    assert!(Role::first_where(Role::id.eq(role.id)).await.unwrap().is_none());
}

#[laravel::test]
async fn super_admin_role_is_protected_and_staff_cannot_access_roles(app: Application) {
    let owner = User::factory().owner().create().await.unwrap();
    let staff = User::factory().create().await.unwrap();
    sync_shield_permissions().await.unwrap();

    let super_admin = Role::first_where(Role::name.eq(SUPER_ADMIN_ROLE))
        .await
        .unwrap()
        .unwrap();

    app.get("/roles").acting_as(&staff).await.assert_status(403);

    app.put(&format!("/roles/{}", super_admin.id))
        .acting_as(&owner)
        .json(json!({
            "name": "renamed_admin",
            "permissions": [],
        }))
        .await
        .assert_invalid(&["name"]);

    app.delete(&format!("/roles/{}", super_admin.id))
        .acting_as(&owner)
        .await
        .assert_status(403);
}

#[laravel::test]
async fn staff_with_super_admin_or_specific_permissions_can_access_allowed_routes(app: Application) {
    sync_shield_permissions().await.unwrap();

    let super_admin_role = Role::first_where(Role::name.eq(SUPER_ADMIN_ROLE))
        .await
        .unwrap()
        .unwrap();

    // Non-owner user assigned super_admin can access every route.
    let admin_staff = User::factory().create().await.unwrap();
    let role_id = super_admin_role.id;
    let admin_id = admin_staff.id;
    db::query!(
        "INSERT INTO model_has_roles (role_id, model_type, model_id) VALUES ({role_id}, {USER_MORPH}, {admin_id})"
    )
    .insert()
    .await
    .unwrap();

    app.get("/").acting_as(&admin_staff).await.assert_ok();
    app.get("/invoices").acting_as(&admin_staff).await.assert_ok();
    app.get("/customers").acting_as(&admin_staff).await.assert_ok();
    app.get("/products").acting_as(&admin_staff).await.assert_ok();
    app.get("/payments").acting_as(&admin_staff).await.assert_ok();
    app.get("/reports").acting_as(&admin_staff).await.assert_ok();
    app.get("/users").acting_as(&admin_staff).await.assert_ok();
    app.get("/roles").acting_as(&admin_staff).await.assert_ok();
    app.get("/settings").acting_as(&admin_staff).await.assert_ok();
    app.get("/currencies").acting_as(&admin_staff).await.assert_ok();
    app.get("/exchange-rates").acting_as(&admin_staff).await.assert_ok();

    // Staff with a custom role having only view_any_customer can access /customers, not /settings or /roles.
    let custom_role = laravel::model::create!(Role {
        name: "customer_viewer",
        guard_name: DEFAULT_GUARD,
    })
    .await
    .unwrap();
    let view_customer = Permission::first_where(Permission::name.eq("view_any_customer"))
        .await
        .unwrap()
        .unwrap();
    let custom_role_id = custom_role.id;
    let perm_id = view_customer.id;
    db::query!(
        "INSERT INTO role_has_permissions (permission_id, role_id) VALUES ({perm_id}, {custom_role_id})"
    )
    .insert()
    .await
    .unwrap();

    let viewer = User::factory().create().await.unwrap();
    let viewer_id = viewer.id;
    db::query!(
        "INSERT INTO model_has_roles (role_id, model_type, model_id) VALUES ({custom_role_id}, {USER_MORPH}, {viewer_id})"
    )
    .insert()
    .await
    .unwrap();

    app.get("/customers").acting_as(&viewer).await.assert_ok();
    app.get("/").acting_as(&viewer).await.assert_status(403);
    app.get("/invoices").acting_as(&viewer).await.assert_status(403);
    app.get("/settings").acting_as(&viewer).await.assert_status(403);
    app.get("/roles").acting_as(&viewer).await.assert_status(403);
    app.get("/users").acting_as(&viewer).await.assert_status(403);
}

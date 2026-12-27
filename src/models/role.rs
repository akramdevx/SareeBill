use laravel::db;
use laravel::model::{BelongsToMany, create, join_row, model};
use laravel::time::Timestamp;
use serde::Serialize;

use super::User;

/// The `model_type` InvoiceKit stored for users in `model_has_roles`.
pub const USER_MORPH: &str = "App\\Models\\User";
pub const DEFAULT_GUARD: &str = "web";
pub const SUPER_ADMIN_ROLE: &str = "super_admin";

#[model]
pub struct Permission {
    pub id: i64,
    pub name: String,
    pub guard_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub guard_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many(foreign_join_key = "role_id", related_join_key = "model_id")]
    pub users: BelongsToMany<User, UserRole>,

    #[belongs_to_many(foreign_join_key = "role_id", related_join_key = "permission_id")]
    pub permissions: BelongsToMany<Permission, RolePermission>,
}

impl Role {
    pub fn is_super_admin(&self) -> bool {
        self.name == SUPER_ADMIN_ROLE
    }
}

/// A row of `model_has_roles`.
#[join_row(table = "model_has_roles")]
pub struct UserRole {
    pub model_type: String,
}

/// A row of `role_has_permissions`.
#[join_row(table = "role_has_permissions")]
pub struct RolePermission {}

pub struct PermissionSpec {
    pub name: &'static str,
    pub label: &'static str,
}

pub struct PermissionGroupSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub permissions: &'static [PermissionSpec],
}

#[derive(Debug, Clone, Serialize)]
pub struct PermissionOption {
    pub id: i64,
    pub name: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PermissionGroup {
    pub key: String,
    pub label: String,
    pub category: String,
    pub permissions: Vec<PermissionOption>,
}

/// Filament Shield–style permission catalog grouped by resource and page.
pub const PERMISSION_GROUPS: &[PermissionGroupSpec] = &[
    PermissionGroupSpec {
        key: "invoice",
        label: "Invoices",
        category: "resource",
        permissions: &[
            PermissionSpec {
                name: "view_any_invoice",
                label: "View Any",
            },
            PermissionSpec {
                name: "view_invoice",
                label: "View",
            },
            PermissionSpec {
                name: "create_invoice",
                label: "Create",
            },
            PermissionSpec {
                name: "update_invoice",
                label: "Update",
            },
            PermissionSpec {
                name: "delete_invoice",
                label: "Delete",
            },
            PermissionSpec {
                name: "issue_invoice",
                label: "Issue",
            },
            PermissionSpec {
                name: "cancel_invoice",
                label: "Cancel",
            },
            PermissionSpec {
                name: "duplicate_invoice",
                label: "Duplicate",
            },
            PermissionSpec {
                name: "pay_invoice",
                label: "Record payment",
            },
        ],
    },
    PermissionGroupSpec {
        key: "customer",
        label: "Customers",
        category: "resource",
        permissions: &[
            PermissionSpec {
                name: "view_any_customer",
                label: "View Any",
            },
            PermissionSpec {
                name: "view_customer",
                label: "View",
            },
            PermissionSpec {
                name: "create_customer",
                label: "Create",
            },
            PermissionSpec {
                name: "update_customer",
                label: "Update",
            },
            PermissionSpec {
                name: "delete_customer",
                label: "Delete",
            },
        ],
    },
    PermissionGroupSpec {
        key: "product",
        label: "Products & Services",
        category: "resource",
        permissions: &[
            PermissionSpec {
                name: "view_any_product",
                label: "View Any",
            },
            PermissionSpec {
                name: "view_product",
                label: "View",
            },
            PermissionSpec {
                name: "create_product",
                label: "Create",
            },
            PermissionSpec {
                name: "update_product",
                label: "Update",
            },
            PermissionSpec {
                name: "delete_product",
                label: "Delete",
            },
        ],
    },
    PermissionGroupSpec {
        key: "payment",
        label: "Payments",
        category: "resource",
        permissions: &[
            PermissionSpec {
                name: "view_any_payment",
                label: "View Any",
            },
            PermissionSpec {
                name: "view_payment",
                label: "View",
            },
            PermissionSpec {
                name: "reverse_payment",
                label: "Reverse",
            },
        ],
    },
    PermissionGroupSpec {
        key: "user",
        label: "Users",
        category: "resource",
        permissions: &[
            PermissionSpec {
                name: "view_any_user",
                label: "View Any",
            },
            PermissionSpec {
                name: "view_user",
                label: "View",
            },
            PermissionSpec {
                name: "create_user",
                label: "Create",
            },
            PermissionSpec {
                name: "update_user",
                label: "Update",
            },
            PermissionSpec {
                name: "delete_user",
                label: "Delete",
            },
        ],
    },
    PermissionGroupSpec {
        key: "role",
        label: "Roles",
        category: "resource",
        permissions: &[
            PermissionSpec {
                name: "view_any_role",
                label: "View Any",
            },
            PermissionSpec {
                name: "view_role",
                label: "View",
            },
            PermissionSpec {
                name: "create_role",
                label: "Create",
            },
            PermissionSpec {
                name: "update_role",
                label: "Update",
            },
            PermissionSpec {
                name: "delete_role",
                label: "Delete",
            },
        ],
    },
    PermissionGroupSpec {
        key: "pages",
        label: "Pages",
        category: "page",
        permissions: &[
            PermissionSpec {
                name: "view_dashboard",
                label: "Dashboard",
            },
            PermissionSpec {
                name: "view_reports",
                label: "Reports",
            },
            PermissionSpec {
                name: "export_reports",
                label: "Export CSV",
            },
            PermissionSpec {
                name: "manage_settings",
                label: "Settings",
            },
        ],
    },
];

pub fn all_permission_names() -> Vec<&'static str> {
    PERMISSION_GROUPS
        .iter()
        .flat_map(|group| group.permissions.iter().map(|p| p.name))
        .collect()
}

/// Ensures every catalog permission and the `super_admin` role exist in the database,
/// attaching all permissions to `super_admin`. Returns the count of newly created permissions.
pub async fn sync_shield_permissions() -> laravel::Result<usize> {
    let mut created_count = 0usize;

    for group in PERMISSION_GROUPS {
        for spec in group.permissions {
            let name = spec.name;
            let exists = Permission::query()
                .filter(Permission::name.eq(name) & Permission::guard_name.eq(DEFAULT_GUARD))
                .exists()
                .await?;
            if !exists {
                db::query!(
                    "INSERT INTO permissions (name, guard_name, created_at, updated_at) VALUES ({name}, {DEFAULT_GUARD}, NOW(), NOW()) ON CONFLICT (name, guard_name) DO NOTHING"
                )
                .insert()
                .await?;
                created_count += 1;
            }
        }
    }

    let super_admin =
        match Role::first_where(Role::name.eq(SUPER_ADMIN_ROLE) & Role::guard_name.eq(DEFAULT_GUARD)).await? {
            Some(role) => role,
            None => {
                create!(Role {
                    name: SUPER_ADMIN_ROLE,
                    guard_name: DEFAULT_GUARD,
                })
                .await?
            }
        };

    let super_admin_id = super_admin.id;
    let all_perms = Permission::query()
        .filter(Permission::guard_name.eq(DEFAULT_GUARD))
        .get()
        .await?;

    for perm in all_perms {
        let perm_id = perm.id;
        db::query!(
            "INSERT INTO role_has_permissions (permission_id, role_id) VALUES ({perm_id}, {super_admin_id}) ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    Ok(created_count)
}

/// Returns the permission catalog mapped to database `permissions` IDs, preserving Shield grouping.
pub async fn grouped_permissions() -> laravel::Result<Vec<PermissionGroup>> {
    let rows = Permission::query()
        .filter(Permission::guard_name.eq(DEFAULT_GUARD))
        .order_by(Permission::id)
        .get()
        .await?;

    let by_name: std::collections::HashMap<&str, i64> = rows.iter().map(|p| (p.name.as_str(), p.id)).collect();

    let mut groups = Vec::with_capacity(PERMISSION_GROUPS.len());
    for group in PERMISSION_GROUPS {
        let mut perms = Vec::with_capacity(group.permissions.len());
        for spec in group.permissions {
            if let Some(&id) = by_name.get(spec.name) {
                perms.push(PermissionOption {
                    id,
                    name: spec.name.to_owned(),
                    label: spec.label.to_owned(),
                });
            }
        }
        groups.push(PermissionGroup {
            key: group.key.to_owned(),
            label: group.label.to_owned(),
            category: group.category.to_owned(),
            permissions: perms,
        });
    }

    Ok(groups)
}

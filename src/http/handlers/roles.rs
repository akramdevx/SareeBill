use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{
    DEFAULT_GUARD, Permission, Role, SUPER_ADMIN_ROLE, USER_MORPH, grouped_permissions,
    sync_shield_permissions,
};

#[laravel::input]
#[validate(authenticated)]
pub struct RoleInput {
    #[validate(required, max_length(100))]
    pub name: String,
    #[serde(default)]
    pub permissions: Vec<i64>,
}

#[laravel::query]
pub struct RoleFilters {
    pub search: Option<String>,
    pub sort: Option<String>,
    pub dir: Option<String>,
}

pub async fn index(Query(filters): Query<RoleFilters>) -> laravel::Result<Page> {
    sync_shield_permissions().await?;

    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let sort = match filters.sort.as_deref() {
        Some("name" | "guard_name" | "id") => filters.sort.as_deref().unwrap(),
        _ => "name",
    };
    let dir = match filters.dir.as_deref() {
        Some("desc") => "desc",
        _ => "asc",
    };
    let asc = dir == "asc";

    let total_permissions = Permission::query()
        .filter(Permission::guard_name.eq(DEFAULT_GUARD))
        .count()
        .await?;

    let matching_ids: Option<Vec<i64>> = if let Some(term) = search {
        let pattern = format!("%{term}%");
        let rows = db::query!(
            "SELECT id FROM roles
             WHERE name ILIKE {pattern} OR guard_name ILIKE {pattern}"
        )
        .select()
        .await?;
        let mut ids = Vec::with_capacity(rows.len());
        for row in rows {
            ids.push(row.try_get::<i64>("id")?);
        }
        Some(ids)
    } else {
        None
    };

    let mut query = Role::query();
    if let Some(ids) = matching_ids {
        if ids.is_empty() {
            query = query.filter(Role::id.eq(-1i64));
        } else {
            query = query.filter(Role::id.is_in(ids));
        }
    }

    let query = match (sort, asc) {
        ("guard_name", true) => query.order_by(Role::guard_name),
        ("guard_name", false) => query.latest(Role::guard_name),
        ("id", true) => query.order_by(Role::id),
        ("id", false) => query.latest(Role::id),
        (_, true) => query.order_by(Role::name),
        (_, false) => query.latest(Role::name),
    };

    let roles = query.paginate(25).await?.with_query_string();

    let mut counts: std::collections::HashMap<i64, (i64, i64)> = std::collections::HashMap::new();
    for role in roles.items() {
        let role_id = role.id;
        let permissions_count = db::query!(
            "SELECT COUNT(*)::bigint FROM role_has_permissions WHERE role_id = {role_id}"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

        let users_count = db::query!(
            "SELECT COUNT(*)::bigint FROM model_has_roles WHERE role_id = {role_id} AND model_type = {USER_MORPH}"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

        counts.insert(role.id, (permissions_count, users_count));
    }

    let paginator = roles.map(|role| {
        let (permissions_count, users_count) = counts.get(&role.id).copied().unwrap_or((0, 0));
        serde_json::json!({
            "id": role.id,
            "name": role.name,
            "guard_name": role.guard_name,
            "is_super_admin": role.is_super_admin(),
            "permissions_count": permissions_count,
            "users_count": users_count,
            "updated_at": role.updated_at,
        })
    });

    Ok(inertia::render(
        "roles/Index",
        props! {
            roles => paginator,
            total_permissions => total_permissions,
            filters => serde_json::json!({
                "search": search.unwrap_or_default(),
                "sort": sort,
                "dir": dir,
            }),
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    sync_shield_permissions().await?;
    let groups = grouped_permissions().await?;

    Ok(inertia::render(
        "roles/Create",
        props! {
            groups => groups,
            default_guard => DEFAULT_GUARD,
        },
    ))
}

pub async fn store(Valid(form): Valid<RoleInput>) -> laravel::Result<Redirect> {
    let name = form.name.trim();
    if name.is_empty() {
        invalid!(name => lang::get!("Role name is required."));
    }

    let taken = Role::query()
        .filter(Role::name.eq(name) & Role::guard_name.eq(DEFAULT_GUARD))
        .exists()
        .await?;
    if taken {
        invalid!(name => lang::get!("A role with this name already exists."));
    }

    let role = db::transaction(async |_| {
        let role = create!(Role {
            name,
            guard_name: DEFAULT_GUARD,
        })
        .await?;

        sync_role_permissions(role.id, &form.permissions).await?;
        Ok(role)
    })
    .await?;

    Ok(Redirect::to(format!("/roles/{}/edit", role.id)).with("status", lang::get!("Saved.")))
}

pub async fn edit(role: Role) -> laravel::Result<Page> {
    sync_shield_permissions().await?;
    let groups = grouped_permissions().await?;

    let role_id = role.id;
    let rows = db::query!(
        "SELECT permission_id FROM role_has_permissions WHERE role_id = {role_id} ORDER BY permission_id"
    )
    .select()
    .await?;
    let mut permission_ids = Vec::with_capacity(rows.len());
    for row in rows {
        permission_ids.push(row.try_get::<i64>("permission_id")?);
    }

    Ok(inertia::render(
        "roles/Edit",
        props! {
            role => serde_json::json!({
                "id": role.id,
                "name": role.name,
                "guard_name": role.guard_name,
                "is_super_admin": role.is_super_admin(),
                "permission_ids": permission_ids,
            }),
            groups => groups,
        },
    ))
}

pub async fn update(mut role: Role, Valid(form): Valid<RoleInput>) -> laravel::Result<Redirect> {
    let name = form.name.trim();
    if name.is_empty() {
        invalid!(name => lang::get!("Role name is required."));
    }

    if role.is_super_admin() && name != SUPER_ADMIN_ROLE {
        invalid!(name => lang::get!("The super_admin role cannot be renamed."));
    }

    let taken = Role::query()
        .filter(Role::name.eq(name) & Role::guard_name.eq(DEFAULT_GUARD) & Role::id.ne(role.id))
        .exists()
        .await?;
    if taken {
        invalid!(name => lang::get!("A role with this name already exists."));
    }

    db::transaction(async |_| {
        if !role.is_super_admin() {
            update!(role { name: name }).await?;
        }

        if role.is_super_admin() {
            // Super admin always retains every permission.
            let all_ids: Vec<i64> = Permission::query()
                .filter(Permission::guard_name.eq(DEFAULT_GUARD))
                .pluck(Permission::id)
                .await?;
            sync_role_permissions(role.id, &all_ids).await?;
        } else {
            sync_role_permissions(role.id, &form.permissions).await?;
        }
        Ok(())
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Saved.")))
}

pub async fn destroy(role: Role) -> laravel::Result<Redirect> {
    if role.is_super_admin() {
        return Err(laravel::abort(403));
    }

    let role_id = role.id;
    db::transaction(async |_| {
        db::query!("DELETE FROM role_has_permissions WHERE role_id = {role_id}")
            .delete()
            .await?;
        db::query!("DELETE FROM model_has_roles WHERE role_id = {role_id}")
            .delete()
            .await?;
        db::query!("DELETE FROM roles WHERE id = {role_id}")
            .delete()
            .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/roles").with("status", lang::get!("Role deleted.")))
}

async fn sync_role_permissions(role_id: i64, permission_ids: &[i64]) -> laravel::Result<()> {
    db::query!("DELETE FROM role_has_permissions WHERE role_id = {role_id}")
        .delete()
        .await?;

    for &permission_id in permission_ids {
        let exists = Permission::query()
            .filter(Permission::id.eq(permission_id) & Permission::guard_name.eq(DEFAULT_GUARD))
            .exists()
            .await?;
        if exists {
            db::query!(
                "INSERT INTO role_has_permissions (permission_id, role_id) VALUES ({permission_id}, {role_id}) ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?;
        }
    }

    Ok(())
}

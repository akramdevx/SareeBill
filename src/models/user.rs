use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::role::{Role, SUPER_ADMIN_ROLE, USER_MORPH, UserRole, all_permission_names};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// `true` for the single owner; `NULL` for every staff account.
    pub is_owner: Option<bool>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many(foreign_join_key = "model_id", related_join_key = "role_id")]
    pub roles: BelongsToMany<Role, UserRole>,
}

impl User {
    pub fn is_business_owner(&self) -> bool {
        self.is_owner == Some(true)
    }

    pub async fn role_names(&self) -> laravel::Result<Vec<String>> {
        let user_id = self.id;
        let rows = laravel::db::query!(
            "SELECT r.name FROM roles r
             INNER JOIN model_has_roles mr ON mr.role_id = r.id
             WHERE mr.model_type = {USER_MORPH} AND mr.model_id = {user_id}
             ORDER BY r.name"
        )
        .select()
        .await?;

        let mut names = Vec::with_capacity(rows.len());
        for row in rows {
            names.push(row.try_get::<String>("name")?);
        }
        Ok(names)
    }

    pub async fn has_role(&self, role_name: &str) -> laravel::Result<bool> {
        let user_id = self.id;
        let exists = laravel::db::query!(
            "SELECT 1 FROM roles r
             INNER JOIN model_has_roles mr ON mr.role_id = r.id
             WHERE mr.model_type = {USER_MORPH} AND mr.model_id = {user_id} AND r.name = {role_name}
             LIMIT 1"
        )
        .select_one()
        .await?
        .is_some();

        Ok(exists)
    }

    pub async fn permission_names(&self) -> laravel::Result<Vec<String>> {
        if self.is_business_owner() || self.has_role(SUPER_ADMIN_ROLE).await? {
            return Ok(all_permission_names().into_iter().map(str::to_owned).collect());
        }

        let user_id = self.id;
        let rows = laravel::db::query!(
            "SELECT DISTINCT p.name FROM permissions p
             WHERE p.id IN (
                 SELECT rp.permission_id FROM role_has_permissions rp
                 INNER JOIN model_has_roles mr ON mr.role_id = rp.role_id
                 WHERE mr.model_type = {USER_MORPH} AND mr.model_id = {user_id}
                 UNION
                 SELECT mp.permission_id FROM model_has_permissions mp
                 WHERE mp.model_type = {USER_MORPH} AND mp.model_id = {user_id}
             )
             ORDER BY p.name"
        )
        .select()
        .await?;

        let mut names = Vec::with_capacity(rows.len());
        for row in rows {
            names.push(row.try_get::<String>("name")?);
        }
        Ok(names)
    }

    pub async fn has_permission(&self, permission_name: &str) -> laravel::Result<bool> {
        if self.is_business_owner() || self.has_role(SUPER_ADMIN_ROLE).await? {
            return Ok(true);
        }

        let user_id = self.id;
        let exists = laravel::db::query!(
            "SELECT 1 FROM permissions p
             WHERE p.name = {permission_name}
               AND (
                   EXISTS (
                       SELECT 1 FROM role_has_permissions rp
                       INNER JOIN model_has_roles mr ON mr.role_id = rp.role_id
                       WHERE rp.permission_id = p.id
                         AND mr.model_type = {USER_MORPH}
                         AND mr.model_id = {user_id}
                   )
                   OR EXISTS (
                       SELECT 1 FROM model_has_permissions mp
                       WHERE mp.permission_id = p.id
                         AND mp.model_type = {USER_MORPH}
                         AND mp.model_id = {user_id}
                   )
               )
             LIMIT 1"
        )
        .select_one()
        .await?
        .is_some();

        Ok(exists)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            is_owner: None,
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn owner(self) -> Self {
        self.state(|user, _| user.is_owner(Some(true)))
    }
}

/// Only the single business owner can access or change ledger resources; payments and records
/// are never deleted through normal CRUD actions.
pub struct OwnerPolicy;

#[policy]
impl OwnerPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_business_owner()
    }

    pub fn view(user: &User) -> bool {
        user.is_business_owner()
    }

    pub fn create(user: &User) -> bool {
        user.is_business_owner()
    }

    pub fn update(user: &User) -> bool {
        user.is_business_owner()
    }

    pub fn delete(_user: &User) -> bool {
        false
    }

    pub fn delete_any(_user: &User) -> bool {
        false
    }

    pub fn manage(user: &User) -> bool {
        user.is_business_owner()
    }
}

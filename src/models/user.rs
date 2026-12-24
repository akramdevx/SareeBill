use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::role::{Role, UserRole};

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

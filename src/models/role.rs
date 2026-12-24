use laravel::model::{BelongsToMany, join_row, model};
use laravel::time::Timestamp;

use super::User;

/// The `model_type` InvoiceKit stored for users in `model_has_roles`.
pub const USER_MORPH: &str = "App\\Models\\User";

#[model]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub guard_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many(foreign_join_key = "role_id", related_join_key = "model_id")]
    pub users: BelongsToMany<User, UserRole>,
}

/// A row of `model_has_roles`.
#[join_row(table = "model_has_roles")]
pub struct UserRole {
    pub model_type: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

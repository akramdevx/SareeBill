use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Role, USER_MORPH, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateUser {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(required, min_length(12), max_length(72))]
    pub password: Password,
    #[serde(default)]
    pub roles: Vec<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(min_length(12), max_length(72))]
    pub password: Option<Password>,
    #[serde(default)]
    pub roles: Vec<i64>,
}

pub async fn index() -> laravel::Result<Page> {
    let users = User::query()
        .with(User::roles)
        .order_by(User::id)
        .paginate(25)
        .await?
        .map(|user| {
            serde_json::json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "is_owner": user.is_business_owner(),
                "roles": user.roles.iter().map(|role| serde_json::json!({
                    "id": role.id,
                    "name": role.name,
                })).collect::<Vec<_>>(),
            })
        });

    Ok(inertia::render("users/Index", props! { users => users }))
}

pub async fn create() -> laravel::Result<Page> {
    let roles = Role::query().order_by(Role::name).get().await?;
    Ok(inertia::render("users/Create", props! { roles => roles }))
}

pub async fn store(Valid(form): Valid<CreateUser>) -> laravel::Result<Redirect> {
    let taken = User::query()
        .filter(User::email.eq(&form.email))
        .exists()
        .await?;
    if taken {
        invalid!(email => lang::get!("The email has already been taken."));
    }

    let user = db::transaction(async |_| {
        let user = create!(User {
            name: form.name.trim(),
            email: &form.email,
            password: &form.password,
            is_owner: None::<bool>,
        })
        .await?;

        sync_roles(user.id, &form.roles).await?;
        Ok(user)
    })
    .await?;

    Ok(Redirect::to(format!("/users/{}/edit", user.id))
        .with("status", lang::get!("Saved.")))
}

pub async fn edit(mut user: User) -> laravel::Result<Page> {
    user.load(User::roles).await?;
    let roles = Role::query().order_by(Role::name).get().await?;

    Ok(inertia::render(
        "users/Edit",
        props! {
            user => serde_json::json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "is_owner": user.is_business_owner(),
                "role_ids": user.roles.iter().map(|role| role.id).collect::<Vec<_>>(),
            }),
            roles => roles,
        },
    ))
}

pub async fn update(
    mut user: User,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    let taken = User::query()
        .filter(User::email.eq(&form.email) & User::id.ne(user.id))
        .exists()
        .await?;
    if taken {
        invalid!(email => lang::get!("The email has already been taken."));
    }

    db::transaction(async |_| {
        if let Some(password) = &form.password {
            update!(user {
                name: form.name.trim(),
                email: &form.email,
                password: password,
            })
            .await?;
        } else {
            update!(user {
                name: form.name.trim(),
                email: &form.email,
            })
            .await?;
        }

        sync_roles(user.id, &form.roles).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Saved.")))
}

pub async fn destroy(user: User) -> laravel::Result<Redirect> {
    if user.is_business_owner() {
        return Err(laravel::abort(403));
    }

    let user_id = user.id;
    db::transaction(async |_| {
        db::query!("DELETE FROM model_has_roles WHERE model_type = {USER_MORPH} AND model_id = {user_id}")
            .delete()
            .await?;
        db::query!("DELETE FROM users WHERE id = {user_id}")
            .delete()
            .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/users").with("status", lang::get!("User deleted.")))
}

async fn sync_roles(user_id: i64, role_ids: &[i64]) -> laravel::Result<()> {
    db::query!("DELETE FROM model_has_roles WHERE model_type = {USER_MORPH} AND model_id = {user_id}")
        .delete()
        .await?;

    for &role_id in role_ids {
        let exists = Role::query().filter(Role::id.eq(role_id)).exists().await?;
        if exists {
            db::query!(
                "INSERT INTO model_has_roles (role_id, model_type, model_id) VALUES ({role_id}, {USER_MORPH}, {user_id}) ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?;
        }
    }

    Ok(())
}

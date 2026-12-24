use laravel::console::{Console, command};
use laravel::lang;
use laravel::model::create;

use crate::models::User;

/// Validate and create the single business owner account.
pub async fn create_owner(name: &str, email: &str, password: &str) -> Result<User, String> {
    let name = name.trim();
    let email = email.trim().to_ascii_lowercase();

    if name.is_empty() || name.chars().count() > 100 {
        return Err(lang::get!("Name must be between 1 and 100 characters."));
    }
    if email.is_empty() || email.len() > 255 || !email.contains('@') {
        return Err(lang::get!("Enter a valid email address."));
    }
    if password.chars().count() < 12 || password.len() > 72 {
        return Err(lang::get!("Password must be between 12 and 72 characters."));
    }

    let owner_exists = User::query()
        .filter(User::is_owner.eq(Some(true)))
        .exists()
        .await
        .map_err(|error| error.to_string())?;

    if owner_exists {
        return Err(lang::get!("An owner account already exists."));
    }

    let email_taken = User::query()
        .filter(User::email.eq(&email))
        .exists()
        .await
        .map_err(|error| error.to_string())?;

    if email_taken {
        return Err(lang::get!("The email has already been taken."));
    }

    create!(User {
        name,
        email: &email,
        password,
        is_owner: Some(true),
    })
    .await
    .map_err(|error| error.to_string())
}

/// Create the single business owner account.
#[command("invoice:owner")]
pub async fn owner(console: &mut Console) -> laravel::Result<u8> {
    let exists = User::query()
        .filter(User::is_owner.eq(Some(true)))
        .exists()
        .await?;

    if exists {
        console.info(lang::get!("An owner account already exists."));

        return Ok(0);
    }

    let existing_emails: Vec<String> = User::query()
        .pluck(User::email)
        .await?
        .into_iter()
        .map(|email| email.to_ascii_lowercase())
        .collect();

    let name = console
        .ask(lang::get!("Owner name"))
        .required(true)
        .validate(|value: &String| {
            let trimmed = value.trim();
            if trimmed.is_empty() || trimmed.chars().count() > 100 {
                Err("Name must be between 1 and 100 characters.")
            } else {
                Ok(())
            }
        })
        .await?;

    let email = console
        .ask(lang::get!("Owner email"))
        .required(true)
        .validate(move |value: &String| {
            let normalized = value.trim().to_ascii_lowercase();
            if normalized.is_empty() || normalized.len() > 255 || !normalized.contains('@') {
                Err("Enter a valid email address.")
            } else if existing_emails.contains(&normalized) {
                Err("The email has already been taken.")
            } else {
                Ok(())
            }
        })
        .await?;

    let password = console
        .password(lang::get!("Owner password (12-72 characters)"))
        .required(true)
        .validate(|value: &String| {
            if value.chars().count() < 12 || value.len() > 72 {
                Err("Password must be between 12 and 72 characters.")
            } else {
                Ok(())
            }
        })
        .await?;

    match create_owner(&name, &email, &password).await {
        Ok(_) => {
            console.success(lang::get!("Owner account created."));
            Ok(0)
        }
        Err(message) => {
            console.error(message);
            Ok(1)
        }
    }
}

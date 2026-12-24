use laravel::console::{Console, command};

use crate::models::{all_permission_names, sync_shield_permissions};

/// Generate and sync all Filament Shield–style permissions and attach them to `super_admin`.
#[command("shield:generate")]
pub async fn generate(console: &mut Console) -> laravel::Result<u8> {
    let created = sync_shield_permissions().await?;
    let total = all_permission_names().len();

    console.success(format!(
        "Shield permissions synced ({created} created, {total} total). Assigned all permissions to super_admin."
    ));

    Ok(0)
}

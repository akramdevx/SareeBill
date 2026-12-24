use laravel::db::Transaction;

// Same shape as Spatie Permission's tables (teams disabled), which InvoiceKit used to
// store each user's role. Existing `roles` / `model_has_roles` rows import unchanged.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.timestamps();
            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.timestamps();
            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("model_has_permissions", |table| {
            table.string("model_type");
            table.big_integer("model_id").unsigned();
            table.index(["model_id", "model_type"]);
            table.foreign_id("permission_id")
                .unsigned()
                .references("permissions")
                .cascade_on_delete();
            table.primary(["permission_id", "model_id", "model_type"]);
        })
        .await?;

    tx.schema()
        .create("model_has_roles", |table| {
            table.string("model_type");
            table.big_integer("model_id").unsigned();
            table.index(["model_id", "model_type"]);
            table.foreign_id("role_id").unsigned().references("roles").cascade_on_delete();
            table.primary(["role_id", "model_id", "model_type"]);
        })
        .await?;

    tx.schema()
        .create("role_has_permissions", |table| {
            table.foreign_id("permission_id")
                .unsigned()
                .references("permissions")
                .cascade_on_delete();
            table.foreign_id("role_id").unsigned().references("roles").cascade_on_delete();
            table.primary(["permission_id", "role_id"]);
        })
        .await?;

    Ok(())
}

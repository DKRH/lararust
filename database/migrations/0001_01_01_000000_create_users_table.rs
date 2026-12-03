use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.foreign_uuid("user_id").nullable().references("users").column("id").null_on_delete();
            table.index(["user_id"]);
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await?;

    tx.schema()
        .create("roles", |table| {
            table.uuid("id").primary();
            table.string("name").unique();
            table.string("description").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.uuid("id").primary();
            table.string("name").unique();
            table.string("description").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("role_user", |table| {
            table.foreign_uuid("user_id").references("users").column("id").cascade_on_delete();
            table.foreign_uuid("role_id").references("roles").column("id").cascade_on_delete();
            table.primary(["user_id", "role_id"]);
        })
        .await?;

    tx.schema()
        .create("permission_role", |table| {
            table.foreign_uuid("permission_id").references("permissions").column("id").cascade_on_delete();
            table.foreign_uuid("role_id").references("roles").column("id").cascade_on_delete();
            table.primary(["permission_id", "role_id"]);
        })
        .await?;

    tx.schema()
        .create("permission_user", |table| {
            table.foreign_uuid("permission_id").references("permissions").column("id").cascade_on_delete();
            table.foreign_uuid("user_id").references("users").column("id").cascade_on_delete();
            table.primary(["permission_id", "user_id"]);
        })
        .await
}

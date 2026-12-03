use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};

use crate::models::User;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let can_admin = db::table("role_user")
        .join("roles", col("roles.id").eq(col("role_user.role_id")))
        .filter(col("role_user.user_id").eq(user.id))
        .filter(col("roles.name").eq("admin"))
        .exists()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            user => props! {
                name => &user.name,
                email => &user.email,
            },
            can_admin,
        },
    ))
}

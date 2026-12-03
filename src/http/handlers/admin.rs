use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Permission, Role, User};

#[derive(db::FromRow, Serialize)]
struct AdminUser {
    id: Uuid,
    name: String,
    email: String,
}

#[derive(db::FromRow, Serialize)]
struct Assignment {
    user_id: Uuid,
    role_id: Uuid,
}

#[derive(db::FromRow, Serialize)]
struct PermissionRole {
    permission_id: Uuid,
    role_id: Uuid,
}

#[derive(db::FromRow, Serialize)]
struct PermissionUser {
    permission_id: Uuid,
    user_id: Uuid,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&actor).await?;

    let users: Vec<AdminUser> = db::table("users")
        .select(["id", "name", "email"])
        .order_by("name")
        .get()
        .await?;
    let roles = Role::query().order_by("name").get().await?;
    let permissions = Permission::query().order_by("name").get().await?;
    let user_roles: Vec<Assignment> = db::table("role_user").get().await?;
    let role_permissions: Vec<PermissionRole> = db::table("permission_role").get().await?;
    let user_permissions: Vec<PermissionUser> = db::table("permission_user").get().await?;

    Ok(inertia::render(
        "Admin/Index",
        props! { users, roles, permissions, user_roles, role_permissions, user_permissions },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewNamedAccess {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(max_length(255))]
    description: Option<String>,
}

pub async fn store_role(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<NewNamedAccess>,
) -> laravel::Result<Redirect> {
    ensure_admin(&actor).await?;
    create!(Role {
        name: &input.name,
        description: &input.description
    })
    .await?;
    Ok(Redirect::to("/admin"))
}

pub async fn store_permission(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<NewNamedAccess>,
) -> laravel::Result<Redirect> {
    ensure_admin(&actor).await?;
    create!(Permission {
        name: &input.name,
        description: &input.description
    })
    .await?;
    Ok(Redirect::to("/admin"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct AssignmentInput {
    user_id: Uuid,
    role_id: Uuid,
    enabled: bool,
}

pub async fn update_user_role(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<AssignmentInput>,
) -> laravel::Result<Redirect> {
    ensure_admin(&actor).await?;
    if input.enabled {
        db::table("role_user")
            .insert_or_ignore(db::values! { user_id: input.user_id, role_id: input.role_id })
            .await?;
    } else {
        db::table("role_user")
            .filter(col("user_id").eq(input.user_id) & col("role_id").eq(input.role_id))
            .delete()
            .await?;
    }
    Ok(Redirect::to("/admin"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UserPermissionInput {
    user_id: Uuid,
    permission_id: Uuid,
    enabled: bool,
}

pub async fn update_user_permission(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<UserPermissionInput>,
) -> laravel::Result<Redirect> {
    ensure_admin(&actor).await?;
    if input.enabled {
        db::table("permission_user")
            .insert_or_ignore(db::values! { user_id: input.user_id, permission_id: input.permission_id })
            .await?;
    } else {
        db::table("permission_user")
            .filter(col("user_id").eq(input.user_id) & col("permission_id").eq(input.permission_id))
            .delete()
            .await?;
    }
    Ok(Redirect::to("/admin"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct RolePermissionInput {
    role_id: Uuid,
    permission_id: Uuid,
    enabled: bool,
}

pub async fn update_role_permission(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RolePermissionInput>,
) -> laravel::Result<Redirect> {
    ensure_admin(&actor).await?;
    if input.enabled {
        db::table("permission_role")
            .insert_or_ignore(db::values! { role_id: input.role_id, permission_id: input.permission_id })
            .await?;
    } else {
        db::table("permission_role")
            .filter(col("role_id").eq(input.role_id) & col("permission_id").eq(input.permission_id))
            .delete()
            .await?;
    }
    Ok(Redirect::to("/admin"))
}

async fn ensure_admin(user: &User) -> laravel::Result<()> {
    let has_role = db::table("role_user")
        .join("roles", col("roles.id").eq(col("role_user.role_id")))
        .filter(col("role_user.user_id").eq(user.id))
        .filter(col("roles.name").eq("admin"))
        .exists()
        .await?;

    laravel::abort_unless(has_role, 403)
}

use laravel::db::seeder;
use laravel::db::{self, col};
use laravel::model::create;

use crate::models::{GachaBanner, GachaBannerItem, GachaItem, Permission, Role, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let role: Role = match db::table("roles").filter(col("name").eq("admin")).first().await? {
        Some(role) => role,
        None => {
            create!(Role {
                name: "admin",
                description: "Full access to the admin area"
            })
            .await?
        }
    };

    let mut permissions = Vec::new();
    for name in ["users.manage", "roles.manage", "permissions.manage"] {
        let permission: Permission = match db::table("permissions").filter(col("name").eq(name)).first().await? {
            Some(permission) => permission,
            None => {
                create!(Permission {
                    name,
                    description: "Manage application access"
                })
                .await?
            }
        };
        permissions.push(permission);
    }

    let admin: User = match db::table("users")
        .filter(col("email").eq("admin@example.com"))
        .first()
        .await?
    {
        Some(admin) => admin,
        None => {
            create!(User {
                name: "Admin User",
                email: "admin@example.com",
                password: "password",
            })
            .await?
        }
    };

    db::table("role_user")
        .insert_or_ignore(db::values! { user_id: admin.id, role_id: role.id })
        .await?;

    for permission in permissions {
        db::table("permission_role")
            .insert_or_ignore(db::values! { permission_id: permission.id, role_id: role.id })
            .await?;
    }

    let banner: Option<GachaBanner> = db::table("n_gacha_banners").filter(col("name").eq("Celestial Dreams")).first().await?;
    if banner.is_none() {
        let banner: GachaBanner = create!(GachaBanner { name: Some("Celestial Dreams"), soft_pity_start: Some(75), hard_pity_start: Some(90), uprate5: Some(laravel::numeric::Decimal::from(50)), uprate4: Some(laravel::numeric::Decimal::from(50)) }).await?;
        for (name, rarity) in [("Astral Blade", 5), ("Celestial Staff", 5), ("Moonlight Bow", 4), ("Crimson Sword", 4), ("Azure Tome", 4), ("Iron Sword", 3), ("Wooden Bow", 3), ("Apprentice Tome", 3)] {
            let item: GachaItem = create!(GachaItem { name: Some(name), rarity: Some(rarity) }).await?;
            create!(GachaBannerItem { banner_id: banner.id, item_id: item.id }).await?;
        }
    }

    Ok(())
}

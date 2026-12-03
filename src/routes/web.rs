use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{admin, apps, auth, dashboard, passwords, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    auth::guest_routes(route);

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", auth::logout);
        route.get("/password", passwords::edit);
        route.put("/password", passwords::update);
        route.get("/admin", admin::index);
        route.post("/admin/roles", admin::store_role);
        route.post("/admin/permissions", admin::store_permission);
        route.put("/admin/user-roles", admin::update_user_role);
        route.put("/admin/user-permissions", admin::update_user_permission);
        route.put("/admin/role-permissions", admin::update_role_permission);

        route.get("/b-passbank", apps::passbank);
        route.get("/c-todo", apps::todos);
        route.get("/d-note", apps::notes);
        route.get("/e-url-shortener", apps::short_urls);
        route.get("/h-entertainment", apps::entertainment);
        route.get("/h-entertainment/types", apps::entertainment_types);
        route.get("/k/universe", apps::universes);
        route.get("/k/char", apps::characters);
        route.get("/k/attribute", apps::attributes);
        route.get("/n-gacha", apps::gacha);
        route.get("/n-gacha/banners", apps::gacha_banners);
        route.get("/n-gacha/items", apps::gacha_items);
        route.get("/n-gacha/pull/{record}", apps::gacha_pull);

        route.get("/api/b-passbank", apps::list_passbank);
        route.post("/api/b-passbank", apps::store_passbank);
        route.put("/api/b-passbank/{record}", apps::update_passbank);
        route.delete("/api/b-passbank/{record}", apps::remove_passbank);
        route.put("/api/b-passbank/{record}/restore", apps::restore_passbank);
        route.delete("/api/b-passbank/{record}/forever", apps::delete_passbank_forever);

        route.get("/api/c-todos", apps::list_todos);
        route.post("/api/c-todos", apps::store_todo);
        route.put("/api/c-todos/{record}", apps::update_todo);
        route.patch("/api/c-todos/{record}/complete", apps::update_todo);
        route.delete("/api/c-todos/{record}", apps::remove_todo);
        route.post("/api/c-todos/{record}/restore", apps::restore_todo);
        route.delete("/api/c-todos/{record}/forever", apps::delete_todo_forever);

        route.get("/api/h-entertainment-tracker", apps::list_entertainment);
        route.post("/api/h-entertainment-tracker", apps::store_entertainment);
        route.put("/api/h-entertainment-tracker/{record}", apps::update_entertainment);
        route.delete("/api/h-entertainment-tracker/{record}", apps::remove_entertainment);
        route.put(
            "/api/h-entertainment-tracker/{record}/restore",
            apps::restore_entertainment,
        );
        route.delete(
            "/api/h-entertainment-tracker/{record}/forever",
            apps::delete_entertainment_forever,
        );

        route.get("/api/h-entertainment-tracker-type", apps::list_entertainment_types);
        route.post("/api/h-entertainment-tracker-type", apps::store_entertainment_type);
        route.put(
            "/api/h-entertainment-tracker-type/{record}",
            apps::update_entertainment_type,
        );
        route.delete(
            "/api/h-entertainment-tracker-type/{record}",
            apps::remove_entertainment_type,
        );
        route.put(
            "/api/h-entertainment-tracker-type/{record}/restore",
            apps::restore_entertainment_type,
        );
        route.delete(
            "/api/h-entertainment-tracker-type/{record}/forever",
            apps::delete_entertainment_type_forever,
        );

        route.get("/api/k-universe", apps::list_universes);
        route.post("/api/k-universe", apps::store_universe);
        route.put("/api/k-universe/{record}", apps::update_universe);
        route.delete("/api/k-universe/{record}", apps::remove_universe);
        route.put("/api/k-universe/{record}/restore", apps::restore_universe);
        route.delete("/api/k-universe/{record}/forever", apps::delete_universe_forever);

        route.get("/api/k-attribute", apps::list_attributes);
        route.post("/api/k-attribute", apps::store_attribute);
        route.put("/api/k-attribute/{record}", apps::update_attribute);
        route.delete("/api/k-attribute/{record}", apps::remove_attribute);
        route.put("/api/k-attribute/{record}/restore", apps::restore_attribute);
        route.delete("/api/k-attribute/{record}/forever", apps::delete_attribute_forever);

        route.get("/api/k-char", apps::list_characters);
        route.post("/api/k-char", apps::store_character);
        route.put("/api/k-char/{record}", apps::update_character);
        route.delete("/api/k-char/{record}", apps::remove_character);
        route.put("/api/k-char/{record}/restore", apps::restore_character);
        route.delete("/api/k-char/{record}/forever", apps::delete_character_forever);

        route.get("/api/e-url-shortener", apps::list_short_urls);
        route.post("/api/e-url-shortener", apps::store_short_url);
        route.put("/api/e-url-shortener/{record}", apps::update_short_url);
        route.patch("/api/e-url-shortener/{record}/lock", apps::update_short_url_lock);
        route.delete("/api/e-url-shortener/{record}", apps::remove_short_url);
        route.put("/api/e-url-shortener/{record}/restore", apps::restore_short_url);
        route.delete("/api/e-url-shortener/{record}/forever", apps::delete_short_url_forever);

        route.get("/api/n-gacha/banners", apps::list_gacha_banners);
        route.get("/api/n-gacha/banners/{record}", apps::gacha_banner_detail);
        route.post("/api/n-gacha/banners/{record}/pull", apps::pull_gacha);
        route.get("/api/n-gacha/pity/{record}", apps::get_gacha_pity);
        route.get("/api/n-gacha/history", apps::list_gacha_history);
        route.post("/api/n-gacha/banners", apps::store_gacha_banner);
        route.put("/api/n-gacha/banners/{record}", apps::update_gacha_banner);
        route.delete("/api/n-gacha/banners/{record}", apps::remove_gacha_banner);
        route.get("/api/n-gacha/items", apps::list_gacha_items);
        route.post("/api/n-gacha/items", apps::store_gacha_item);
        route.put("/api/n-gacha/items/{record}", apps::update_gacha_item);
        route.delete("/api/n-gacha/items/{record}", apps::remove_gacha_item);
        route.get("/api/d-notes/labels", apps::list_note_labels);
        route.post("/api/d-notes/labels", apps::store_note_label);
        route.put("/api/d-notes/labels/{record}", apps::update_note_label);
        route.delete("/api/d-notes/labels/{record}", apps::delete_note_label);
        route.get("/api/d-notes", apps::list_notes);
        route.get("/api/d-notes/assignments", apps::list_note_assignments);
        route.post("/api/d-notes", apps::store_note);
        route.put("/api/d-notes/{record}", apps::update_note);
        route.patch("/api/d-notes/{record}/pin", apps::toggle_note_pin);
        route.patch("/api/d-notes/{record}/archive", apps::toggle_note_archive);
        route.delete("/api/d-notes/{record}", apps::move_note_to_trash);
        route.post("/api/d-notes/{record}/restore", apps::restore_note);
        route.delete("/api/d-notes/{record}/forever", apps::delete_note_forever);
        route.post("/api/d-notes/{record}/labels", apps::add_note_label);
        route.delete("/api/d-notes/{record}/labels", apps::remove_note_label);
    });

    route.fallback(async || laravel::abort(404));
}

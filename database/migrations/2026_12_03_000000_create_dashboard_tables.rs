macro_rules! create_audited {
    ($tx:ident, $name:literal, |$table:ident| $columns:block) => {
        $tx.schema().create($name, |$table| {
            $table.uuid("id").primary();
            $columns;
            $table.timestamps();
            $table.soft_deletes();
            $table.string("created_by").nullable();
            $table.string("updated_by").nullable();
            $table.string("deleted_by").nullable();
        })
    };
}

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    create_audited!(tx, "b_passbank", |table| {
        table.text("title");
        table.text("username").nullable();
        table.text("password").nullable();
        table.text("note").nullable();
    })
    .await?;

    create_audited!(tx, "c_todos", |table| {
        table.text("name");
        table.boolean("is_complete").default(false);
    })
    .await?;

    create_audited!(tx, "d_notes", |table| {
        table.text("title");
        table.text("content").nullable();
        table.boolean("is_pinned").default(false);
        table.boolean("is_archived").default(false);
        table.string("color").default("bg-zinc-900");
        table.boolean("is_trashed").default(false);
    })
    .await?;

    create_audited!(tx, "d_labels", |table| { table.text("name"); }).await?;

    tx.schema()
        .create("d_j_note_labels", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("note_id").references("d_notes").cascade_on_delete();
            table.foreign_uuid("label_id").references("d_labels").cascade_on_delete();
            table.timestamps();
            table.soft_deletes();
            table.string("created_by").nullable();
            table.string("updated_by").nullable();
            table.string("deleted_by").nullable();
            table.unique(["note_id", "label_id"]);
        })
        .await?;

    create_audited!(tx, "e_url_shortener", |table| {
        table.text("original_url");
        table.string("shorten_url").unique();
        table.boolean("is_locked").default(false);
        table.text("password").nullable();
        table.timestamp("expire_date").nullable();
    })
    .await?;

    create_audited!(tx, "g_entertainment_tracker_type", |table| {
        table.text("name");
        table.text("desc").nullable();
    })
    .await?;

    create_audited!(tx, "g_entertainment_tracker", |table| {
        table.foreign_uuid("type_id")
            .references("g_entertainment_tracker_type")
            .cascade_on_delete();
        table.text("franchise_title").nullable();
        table.text("entry_title");
        table.string("season").nullable();
        table.string("year").nullable();
        table.text("status_publication").nullable();
        table.text("status_dl").nullable();
        table.text("link_dl").nullable();
        table.text("last_mark").nullable();
    })
    .await?;

    create_audited!(tx, "k_m_universes", |table| {
        table.text("name");
        table.text("desc").nullable();
    })
    .await?;

    create_audited!(tx, "k_m_attributes", |table| {
        table.text("name");
        table.text("desc").nullable();
    })
    .await?;

    create_audited!(tx, "k_m_characters", |table| {
        table.text("name");
        table.text("weapon").nullable();
        table.string("release_version").nullable();
        table.foreign_uuid("universe_id").references("k_m_universes").restrict_on_delete();
        table.foreign_uuid("attribute_id").references("k_m_attributes").restrict_on_delete();
    })
    .await?;

    create_audited!(tx, "n_gacha_items", |table| {
        table.text("name").nullable();
        table.integer("rarity").nullable();
        table.text("image_url").nullable();
        table.text("video_url").nullable();
    })
    .await?;

    create_audited!(tx, "n_gacha_banners", |table| {
        table.text("name").nullable();
        table.integer("soft_pity_start").nullable();
        table.integer("hard_pity_start").nullable();
        table.decimal("uprate5", 5, 2).nullable();
        table.decimal("uprate4", 5, 2).nullable();
    })
    .await?;

    tx.schema()
        .create("n_gacha_banner_items", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("banner_id").references("n_gacha_banners").cascade_on_delete();
            table.foreign_uuid("item_id").references("n_gacha_items").cascade_on_delete();
            table.timestamps();
            table.soft_deletes();
            table.string("created_by").nullable();
            table.string("updated_by").nullable();
            table.string("deleted_by").nullable();
            table.unique(["banner_id", "item_id"]);
        })
        .await?;

    create_audited!(tx, "n_gacha_user_pity", |table| {
        table.foreign_uuid("user_id").references("users").cascade_on_delete();
        table.integer("pity5").default(0);
        table.integer("pity4").default(0);
        table.integer("guarantee5").default(0);
        table.unique(["user_id"]);
    })
    .await?;

    create_audited!(tx, "n_gacha_user_history", |table| {
        table.foreign_uuid("user_id").references("users").cascade_on_delete();
        table.foreign_uuid("item_id").references("n_gacha_items").restrict_on_delete();
        table.text("name").nullable();
        table.integer("rarity").nullable();
        table.timestamp("obtained_at").use_current();
    })
    .await
}

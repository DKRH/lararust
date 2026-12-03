use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    Attribute, Character, EntertainmentEntry, EntertainmentType, GachaBanner, GachaItem, Note, NoteLabel,
    GachaBannerItem, GachaHistory, GachaPity, NoteLabelAssignment, PassbankEntry, ShortUrl, Todo, Universe, User,
};

macro_rules! resource_page {
    ($name:ident, $title:literal, $api:literal, $columns:tt, $fields:tt, $placeholder:literal) => {
        pub async fn $name() -> Page {
            inertia::render(
                "Apps/Resource",
                props! {
                    config => json!({
                        "title": $title,
                        "api": $api,
                        "columns": $columns,
                        "fields": $fields,
                        "searchPlaceholder": $placeholder,
                    }),
                },
            )
        }
    };
}

resource_page!(
    passbank,
    "PassBank",
    "/api/b-passbank",
    [{ "key": "title", "label": "Title" }, { "key": "username", "label": "Username" }],
    [
        { "key": "title", "label": "Title", "required": true },
        { "key": "username", "label": "Username" },
        { "key": "password", "label": "Password", "secret": true },
        { "key": "note", "label": "Note", "type": "textarea" }
    ],
    "Search..."
);

pub async fn todos() -> Page {
    inertia::render("Apps/Todos", ())
}

pub async fn notes() -> Page {
    inertia::render("Apps/Notes", ())
}

resource_page!(
    entertainment,
    "Entertainment Tracker",
    "/api/h-entertainment-tracker",
    [
        { "key": "type_id", "label": "Type", "show": "name" },
        { "key": "entry_title", "label": "Title" },
        { "key": "last_mark", "label": "Last Read" },
        { "key": "link_dl", "label": "Download link" },
        { "key": "status_dl", "label": "Last download" }
    ],
    [
        { "key": "type_id", "label": "Type", "api": "/api/h-entertainment-tracker-type", "required": true },
        { "key": "franchise_title", "label": "Franchise" },
        { "key": "entry_title", "label": "Title", "required": true },
        { "key": "season", "label": "Season" },
        { "key": "year", "label": "Year" },
        { "key": "status_publication", "label": "Publication status" },
        { "key": "status_dl", "label": "Download status" },
        { "key": "link_dl", "label": "Download link" },
        { "key": "last_mark", "label": "Last read" }
    ],
    "Search entertainment..."
);

resource_page!(
    entertainment_types,
    "Entertainment Types",
    "/api/h-entertainment-tracker-type",
    [{ "key": "name", "label": "Name" }, { "key": "desc", "label": "Description" }],
    [{ "key": "name", "label": "Name", "required": true }, { "key": "desc", "label": "Description" }],
    "Search entertainment types..."
);

resource_page!(
    universes,
    "Universes",
    "/api/k-universe",
    [{ "key": "name", "label": "Name" }, { "key": "desc", "label": "Description" }],
    [{ "key": "name", "label": "Name", "required": true }, { "key": "desc", "label": "Description" }],
    "Search..."
);

resource_page!(
    attributes,
    "Attributes",
    "/api/k-attribute",
    [{ "key": "name", "label": "Name" }, { "key": "desc", "label": "Description" }],
    [{ "key": "name", "label": "Name", "required": true }, { "key": "desc", "label": "Description" }],
    "Search..."
);

resource_page!(
    characters,
    "Character Database",
    "/api/k-char",
    [
        { "key": "name", "label": "Name" },
        { "key": "weapon", "label": "Weapon" },
        { "key": "release_version", "label": "Release Version" },
        { "key": "universe_id", "label": "Universe", "show": "name" },
        { "key": "attribute_id", "label": "Attribute", "show": "name" }
    ],
    [
        { "key": "name", "label": "Name", "required": true },
        { "key": "weapon", "label": "Weapon" },
        { "key": "release_version", "label": "Release Version" },
        { "key": "universe_id", "label": "Universe", "api": "/api/k-universe", "required": true },
        { "key": "attribute_id", "label": "Attribute", "api": "/api/k-attribute", "required": true }
    ],
    "Search..."
);

resource_page!(
    short_urls,
    "URL Shortener",
    "/api/e-url-shortener",
    [
        { "key": "original_url", "label": "Original URL" },
        { "key": "shorten_url", "label": "Short code" },
        { "key": "is_locked", "label": "Locked" },
        { "key": "expire_date", "label": "Expires" }
    ],
    [
        { "key": "original_url", "label": "Original URL", "required": true },
        { "key": "password", "label": "Password (optional)", "secret": true },
        { "key": "expire_date", "label": "Expiry date", "type": "datetime-local" },
        { "key": "is_locked", "label": "Locked", "type": "checkbox" }
    ],
    "Search URLs..."
);

resource_page!(
    gacha_banners,
    "Gacha Banners",
    "/api/n-gacha/banners",
    [{ "key": "name", "label": "Banner" }, { "key": "soft_pity_start", "label": "Soft pity" }, { "key": "hard_pity_start", "label": "Hard pity" }],
    [
        { "key": "name", "label": "Name", "required": true },
        { "key": "soft_pity_start", "label": "Soft pity", "type": "number" },
        { "key": "hard_pity_start", "label": "Hard pity", "type": "number" },
        { "key": "uprate5", "label": "5★ rate", "type": "number" },
        { "key": "uprate4", "label": "4★ rate", "type": "number" }
    ],
    "Search banners..."
);

resource_page!(
    gacha_items,
    "Gacha Items",
    "/api/n-gacha/items",
    [{ "key": "name", "label": "Name" }, { "key": "rarity", "label": "Rarity" }, { "key": "image_url", "label": "Image" }],
    [
        { "key": "name", "label": "Name", "required": true },
        { "key": "rarity", "label": "Rarity", "type": "number" },
        { "key": "image_url", "label": "Image URL" },
        { "key": "video_url", "label": "Video URL" }
    ],
    "Search items..."
);

pub async fn gacha() -> Page {
    inertia::render("Apps/Gacha", ())
}

pub async fn gacha_pull(record: GachaBanner) -> Page {
    inertia::render("Apps/GachaPull", props! { banner_id => record.id.to_string() })
}

pub async fn gacha_banner_detail(record: GachaBanner, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let banner_items = GachaBannerItem::query().filter(GachaBannerItem::banner_id.eq(record.id)).get().await?;
    let mut items = Vec::new();
    for link in banner_items {
        if let Some(item) = GachaItem::find(link.item_id).await? { items.push(item); }
    }
    let pity = GachaPity::query().filter(GachaPity::user_id.eq(user.id)).first().await?;
    let mut payload = serde_json::to_value(record).unwrap_or_else(|_| json!({}));
    payload["items"] = json!(items);
    payload["pity"] = json!(pity);
    Ok(Json(payload))
}

pub async fn get_gacha_pity(record: GachaBanner, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let items = GachaBannerItem::query().filter(GachaBannerItem::banner_id.eq(record.id)).get().await?;
    let mut banner_items = Vec::new();
    for link in items { if let Some(item) = GachaItem::find(link.item_id).await? { banner_items.push(item); } }
    let pity = GachaPity::query().filter(GachaPity::user_id.eq(user.id)).first().await?;
    let pity = pity.map(|value| json!(value)).unwrap_or_else(|| json!({"pity5":0,"pity4":0,"guarantee5":0}));
    Ok(Json(json!({ "pity": pity, "banner": { "soft": record.soft_pity_start, "hard": record.hard_pity_start }, "item": banner_items })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct GachaPullInput { #[serde(default = "default_pull_count")] count: i32 }
fn default_pull_count() -> i32 { 1 }

pub async fn pull_gacha(record: GachaBanner, Authenticated(user): Authenticated<User>, Valid(input): Valid<GachaPullInput>) -> laravel::Result<Json<serde_json::Value>> {
    let mut pity = GachaPity::query().filter(GachaPity::user_id.eq(user.id)).first().await?;
    if pity.is_none() {
        pity = Some(create!(GachaPity { user_id: user.id, pity5: 0, pity4: 0, guarantee5: 0, created_by: Some(user.id.to_string()), updated_by: Some(user.id.to_string()) }).await?);
    }
    let mut pity = pity.unwrap();
    let links = GachaBannerItem::query().filter(GachaBannerItem::banner_id.eq(record.id)).get().await?;
    let mut items = Vec::new();
    for link in links { if let Some(item) = GachaItem::find(link.item_id).await? { items.push(item); } }
    if items.is_empty() { return Err(laravel::abort_with(422, "This banner has no items")); }
    let mut results = Vec::new();
    for _ in 0..input.count.clamp(1, 10) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        let roll = ((now ^ (results.len() as u128).wrapping_mul(7919)) % 10000) as i32;
        let hard5 = record.hard_pity_start.unwrap_or(90);
        let soft5 = record.soft_pity_start.unwrap_or(75);
        let rarity = if pity.pity5 + 1 >= hard5 { 5 } else if pity.pity4 + 1 >= 10 { 4 } else if pity.pity5 >= soft5 - 1 || roll < 60 { 5 } else if roll < 600 { 4 } else { 3 };
        let pool = items.iter().filter(|item| item.rarity.unwrap_or(3) == rarity).collect::<Vec<_>>();
        let available = if pool.is_empty() { &items.iter().collect::<Vec<_>>() } else { &pool };
        let chosen = available[(roll as usize) % available.len()];
        if rarity == 5 { pity.pity5 = 0; pity.pity4 = 0; pity.guarantee5 = 0; }
        else if rarity == 4 { pity.pity5 += 1; pity.pity4 = 0; }
        else { pity.pity5 += 1; pity.pity4 += 1; }
        let history = create!(GachaHistory { user_id: user.id, item_id: chosen.id, name: chosen.name.clone(), rarity: chosen.rarity, obtained_at: laravel::now(), created_by: Some(user.id.to_string()), updated_by: Some(user.id.to_string()) }).await?;
        results.push(json!({ "item": chosen, "history": history }));
    }
    update!(pity { pity5: pity.pity5, pity4: pity.pity4, guarantee5: pity.guarantee5, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(json!({ "results": results, "pity": pity, "banner": record })))
}

pub async fn list_gacha_history(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<GachaHistory>>> {
    Ok(Json(GachaHistory::query().filter(GachaHistory::user_id.eq(user.id)).order_by(GachaHistory::obtained_at.desc()).limit(100).get().await?))
}

#[laravel::query]
pub struct ListFilters {
    pub search: Option<String>,
    pub before: Option<laravel::time::Timestamp>,
    pub limit: Option<u64>,
    pub view: Option<String>,
}

macro_rules! list_api {
    ($function:ident, $model:ty, $table:literal, [$first:literal $(, $rest:literal)* $(,)?]) => {
        pub async fn $function(Query(filters): Query<ListFilters>) -> laravel::Result<Json<Vec<$model>>> {
            let mut query = db::table($table);
            if filters.view.as_deref() != Some("trash") {
                query = query.filter(col("deleted_at").is_null());
            } else {
                query = query.filter(col("deleted_at").is_not_null());
            }
            if let Some(before) = filters.before {
                query = query.filter(col("created_at").lt(before));
            }
            if let Some(search) = filters
                .search
                .as_deref()
                .filter(|search| !search.trim().is_empty())
            {
                let condition = col($first).contains(search) $(| col($rest).contains(search))*;
                query = query.filter(condition);
            }
            let rows = query
                .order_by(col("created_at").desc())
                .order_by(col("id").desc())
                .limit(filters.limit.unwrap_or(50).clamp(1, 100))
                .get()
                .await?;
            Ok(Json(rows))
        }
    };
}

#[laravel::input(fills = PassbankEntry)]
#[validate(authenticated)]
pub struct PassbankInput {
    #[validate(required, max_length(255))]
    title: String,
    username: Option<String>,
    password: Option<String>,
    note: Option<String>,
}

#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct TodoInput {
    #[validate(required, max_length(255))]
    name: String,
    #[serde(default)]
    is_complete: bool,
}

#[laravel::input(fills = EntertainmentType)]
#[validate(authenticated)]
pub struct EntertainmentTypeInput {
    #[validate(required, max_length(255))]
    name: String,
    desc: Option<String>,
}

#[laravel::input(fills = EntertainmentEntry)]
#[validate(authenticated)]
pub struct EntertainmentInput {
    type_id: laravel::str::Uuid,
    franchise_title: Option<String>,
    #[validate(required, max_length(255))]
    entry_title: String,
    season: Option<String>,
    year: Option<String>,
    status_publication: Option<String>,
    status_dl: Option<String>,
    link_dl: Option<String>,
    last_mark: Option<String>,
}

#[laravel::input(fills = Universe)]
#[validate(authenticated)]
pub struct UniverseInput {
    #[validate(required, max_length(255))]
    name: String,
    desc: Option<String>,
}

#[laravel::input(fills = Character)]
#[validate(authenticated)]
pub struct CharacterInput {
    #[validate(required, max_length(255))]
    name: String,
    weapon: Option<String>,
    release_version: Option<String>,
    universe_id: laravel::str::Uuid,
    attribute_id: laravel::str::Uuid,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ShortUrlInput {
    #[validate(required, url)]
    original_url: String,
    password: Option<String>,
    expire_date: Option<laravel::time::Timestamp>,
    #[serde(default)]
    is_locked: bool,
}

#[laravel::input(fills = GachaBanner)]
#[validate(authenticated)]
pub struct GachaBannerInput {
    name: Option<String>,
    soft_pity_start: Option<i32>,
    hard_pity_start: Option<i32>,
    uprate5: Option<f64>,
    uprate4: Option<f64>,
}

#[laravel::input(fills = GachaItem)]
#[validate(authenticated)]
pub struct GachaItemInput {
    name: Option<String>,
    rarity: Option<i32>,
    image_url: Option<String>,
    video_url: Option<String>,
}

list_api!(
    list_passbank,
    PassbankEntry,
    "b_passbank",
    ["title", "username", "note"]
);
list_api!(list_todos, Todo, "c_todos", ["name"]);
list_api!(
    list_entertainment,
    EntertainmentEntry,
    "g_entertainment_tracker",
    ["entry_title", "last_mark", "status_dl", "status_publication", "link_dl"]
);
list_api!(
    list_entertainment_types,
    EntertainmentType,
    "g_entertainment_tracker_type",
    ["name", "desc"]
);
list_api!(list_universes, Universe, "k_m_universes", ["name", "desc"]);
list_api!(list_attributes, Attribute, "k_m_attributes", ["name", "desc"]);
list_api!(
    list_characters,
    Character,
    "k_m_characters",
    ["name", "weapon", "release_version"]
);
list_api!(
    list_short_urls,
    ShortUrl,
    "e_url_shortener",
    ["original_url", "shorten_url"]
);
list_api!(list_gacha_banners, GachaBanner, "n_gacha_banners", ["name"]);
list_api!(list_gacha_items, GachaItem, "n_gacha_items", ["name"]);

macro_rules! resource_mutations {
    ($store:ident, $update:ident, $remove:ident, $restore:ident, $forever:ident, $model:ident, $input:ty) => {
        pub async fn $store(Valid(input): Valid<$input>) -> laravel::Result<Json<$model>> {
            let record = create!($model { ..input }).await?;
            Ok(Json(record))
        }

        pub async fn $update(mut record: $model, Valid(input): Valid<$input>) -> laravel::Result<Json<$model>> {
            update!(record { ..input }).await?;
            Ok(Json(record))
        }

        pub async fn $remove(mut record: $model) -> laravel::Result<Json<$model>> {
            update!(record {
                deleted_at: Some(laravel::now())
            })
            .await?;
            Ok(Json(record))
        }

        pub async fn $restore(mut record: $model) -> laravel::Result<Json<$model>> {
            update!(record { deleted_at: None }).await?;
            Ok(Json(record))
        }

        pub async fn $forever(record: $model) -> laravel::Result<Json<()>> {
            record.delete().await?;
            Ok(Json(()))
        }
    };
}

resource_mutations!(
    store_passbank,
    update_passbank,
    remove_passbank,
    restore_passbank,
    delete_passbank_forever,
    PassbankEntry,
    PassbankInput
);
resource_mutations!(
    store_todo,
    update_todo,
    remove_todo,
    restore_todo,
    delete_todo_forever,
    Todo,
    TodoInput
);
resource_mutations!(
    store_entertainment_type,
    update_entertainment_type,
    remove_entertainment_type,
    restore_entertainment_type,
    delete_entertainment_type_forever,
    EntertainmentType,
    EntertainmentTypeInput
);
resource_mutations!(
    store_entertainment,
    update_entertainment,
    remove_entertainment,
    restore_entertainment,
    delete_entertainment_forever,
    EntertainmentEntry,
    EntertainmentInput
);
resource_mutations!(
    store_universe,
    update_universe,
    remove_universe,
    restore_universe,
    delete_universe_forever,
    Universe,
    UniverseInput
);
#[laravel::input(fills = Attribute)]
#[validate(authenticated)]
pub struct AttributeInput {
    #[validate(required, max_length(255))]
    name: String,
    desc: Option<String>,
}

resource_mutations!(
    store_attribute,
    update_attribute,
    remove_attribute,
    restore_attribute,
    delete_attribute_forever,
    Attribute,
    AttributeInput
);
resource_mutations!(
    store_character,
    update_character,
    remove_character,
    restore_character,
    delete_character_forever,
    Character,
    CharacterInput
);
resource_mutations!(
    store_gacha_banner,
    update_gacha_banner,
    remove_gacha_banner,
    restore_gacha_banner,
    delete_gacha_banner_forever,
    GachaBanner,
    GachaBannerInput
);
resource_mutations!(
    store_gacha_item,
    update_gacha_item,
    remove_gacha_item,
    restore_gacha_item,
    delete_gacha_item_forever,
    GachaItem,
    GachaItemInput
);

#[laravel::input(fills = ShortUrl)]
#[validate(authenticated)]
pub struct ShortUrlUpdate {
    #[validate(required, url)]
    original_url: String,
    password: Option<String>,
    expire_date: Option<laravel::time::Timestamp>,
    #[serde(default)]
    is_locked: bool,
}

pub async fn store_short_url(Valid(input): Valid<ShortUrlInput>) -> laravel::Result<Json<ShortUrl>> {
    let code = laravel::str::uuid().to_string()[..7].to_owned();
    let record = create!(ShortUrl {
        original_url: &input.original_url,
        shorten_url: &code,
        password: &input.password,
        expire_date: input.expire_date,
        is_locked: input.is_locked,
    })
    .await?;
    Ok(Json(record))
}

pub async fn update_short_url(
    mut record: ShortUrl,
    Valid(input): Valid<ShortUrlUpdate>,
) -> laravel::Result<Json<ShortUrl>> {
    update!(record {
        original_url: input.original_url,
        password: input.password,
        expire_date: input.expire_date,
        is_locked: input.is_locked,
    })
    .await?;
    Ok(Json(record))
}

pub async fn remove_short_url(mut record: ShortUrl) -> laravel::Result<Json<ShortUrl>> {
    update!(record {
        deleted_at: Some(laravel::now())
    })
    .await?;
    Ok(Json(record))
}

pub async fn restore_short_url(mut record: ShortUrl) -> laravel::Result<Json<ShortUrl>> {
    update!(record { deleted_at: None }).await?;
    Ok(Json(record))
}

pub async fn delete_short_url_forever(record: ShortUrl) -> laravel::Result<Json<()>> {
    record.delete().await?;
    Ok(Json(()))
}

pub async fn list_note_labels(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<NoteLabel>>> {
    Ok(Json(
        NoteLabel::query()
            .filter(NoteLabel::deleted_at.is_null() & NoteLabel::created_by.eq(user.id.to_string()))
            .order_by(NoteLabel::name)
            .get()
            .await?,
    ))
}

#[laravel::input(fills = Note)]
#[validate(authenticated)]
pub struct NoteInput {
    #[serde(default)]
    title: String,
    content: Option<String>,
    #[serde(default = "default_note_color")]
    color: String,
}

fn default_note_color() -> String {
    "bg-zinc-900".to_owned()
}

#[laravel::input]
#[validate(authenticated)]
pub struct NoteLabelInput {
    label_id: laravel::str::Uuid,
}

pub async fn list_notes(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ListFilters>,
) -> laravel::Result<Json<Vec<Note>>> {
    let view = filters.view.as_deref().unwrap_or("notes");
    let mut query = Note::query().filter(Note::created_by.eq(user.id.to_string()));
    query = match view {
        "trash" => query.filter(Note::is_trashed.eq(true)),
        "archive" => query.filter(Note::is_archived.eq(true) & Note::is_trashed.eq(false)),
        _ => query.filter(Note::is_archived.eq(false) & Note::is_trashed.eq(false)),
    };
    if let Some(search) = filters.search.as_deref().filter(|value| !value.trim().is_empty()) {
        query = query.filter(col("title").contains(search) | col("content").contains(search));
    }
    if let Some(before) = filters.before {
        query = query.filter(Note::created_at.lt(before));
    }
    Ok(Json(query
            .order_by(Note::is_pinned.desc())
            .order_by(Note::updated_at.desc())
            .limit(filters.limit.unwrap_or(50).clamp(1, 100))
            .get()
            .await?))
}

pub async fn list_note_assignments(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<NoteLabelAssignment>>> {
    let assignments = NoteLabelAssignment::query()
        .filter(NoteLabelAssignment::created_by.eq(user.id.to_string()) & NoteLabelAssignment::deleted_at.is_null())
        .get()
        .await?;
    Ok(Json(assignments))
}

pub async fn store_note(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteInput>,
) -> laravel::Result<Json<Note>> {
    if input.title.trim().is_empty() && input.content.as_deref().unwrap_or_default().trim().is_empty() {
        return Err(laravel::abort_with(400, "A title or note content is required"));
    }
    let owner = user.id.to_string();
    let note = create!(Note {
        title: input.title.trim(),
        content: input.content,
        color: input.color,
        created_by: Some(owner.clone()),
        updated_by: Some(owner),
    }).await?;
    Ok(Json(note))
}

pub async fn update_note(
    mut note: Note,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteInput>,
) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { title: input.title.trim(), content: input.content, color: input.color, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn toggle_note_pin(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_pinned: !note.is_pinned, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn toggle_note_archive(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_archived: !note.is_archived, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn move_note_to_trash(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_trashed: true, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn restore_note(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_trashed: false, is_archived: false, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn delete_note_forever(note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<()>> {
    ensure_note_owner(&note, &user)?;
    note.delete().await?;
    Ok(Json(()))
}

pub async fn add_note_label(
    note: Note,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteLabelInput>,
) -> laravel::Result<Json<NoteLabelAssignment>> {
    ensure_note_owner(&note, &user)?;
    let label = NoteLabel::find(input.label_id).await?.or_abort(404)?;
    ensure_label_owner(&label, &user)?;
    let owner = user.id.to_string();
    let assignment = create!(NoteLabelAssignment {
        note_id: note.id,
        label_id: label.id,
        created_by: Some(owner.clone()),
        updated_by: Some(owner),
    }).await?;
    Ok(Json(assignment))
}

pub async fn remove_note_label(
    note: Note,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteLabelInput>,
) -> laravel::Result<Json<()>> {
    ensure_note_owner(&note, &user)?;
    NoteLabelAssignment::query()
        .filter(NoteLabelAssignment::note_id.eq(note.id) & NoteLabelAssignment::label_id.eq(input.label_id))
        .delete()
        .await?;
    Ok(Json(()))
}

pub async fn store_note_label(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewNoteLabel>,
) -> laravel::Result<Json<NoteLabel>> {
    let owner = user.id.to_string();
    Ok(Json(create!(NoteLabel {
        name: input.name.trim(),
        created_by: Some(owner.clone()),
        updated_by: Some(owner),
    }).await?))
}

#[laravel::input(fills = NoteLabel)]
#[validate(authenticated)]
pub struct NewNoteLabel {
    #[validate(required, max_length(100))]
    name: String,
}

pub async fn update_note_label(mut label: NoteLabel, Authenticated(user): Authenticated<User>, Valid(input): Valid<NewNoteLabel>) -> laravel::Result<Json<NoteLabel>> {
    ensure_label_owner(&label, &user)?;
    update!(label { name: input.name.trim(), updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(label))
}

pub async fn delete_note_label(label: NoteLabel, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<()>> {
    ensure_label_owner(&label, &user)?;
    label.delete().await?;
    Ok(Json(()))
}

fn ensure_note_owner(note: &Note, user: &User) -> laravel::Result<()> {
    laravel::abort_unless(note.created_by.as_deref() == Some(user.id.to_string().as_str()), 404)
}

fn ensure_label_owner(label: &NoteLabel, user: &User) -> laravel::Result<()> {
    laravel::abort_unless(label.created_by.as_deref() == Some(user.id.to_string().as_str()), 404)
}

pub async fn update_short_url_lock(
    mut record: ShortUrl,
    Valid(input): Valid<LockInput>,
) -> laravel::Result<Json<ShortUrl>> {
    update!(record {
        is_locked: input.is_locked
    })
    .await?;
    Ok(Json(record))
}

#[laravel::input]
#[validate(authenticated)]
pub struct LockInput {
    is_locked: bool,
}

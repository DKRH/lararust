use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "b_passbank")]
pub struct PassbankEntry {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub title: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub note: Option<String>,
}

#[model(table = "c_todos")]
pub struct Todo {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: String,
    #[default]
    pub is_complete: bool,
}

#[model(table = "d_notes")]
pub struct Note {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub title: String,
    pub content: Option<String>,
    #[default]
    pub is_pinned: bool,
    #[default]
    pub is_archived: bool,
    #[default]
    pub color: String,
    #[default]
    pub is_trashed: bool,
}

#[model(table = "d_labels")]
pub struct NoteLabel {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: String,
}

#[model(table = "d_j_note_labels")]
pub struct NoteLabelAssignment {
    pub id: Uuid,
    pub note_id: Uuid,
    pub label_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
}

#[model(table = "e_url_shortener")]
pub struct ShortUrl {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub original_url: String,
    pub shorten_url: String,
    #[default]
    pub is_locked: bool,
    pub password: Option<String>,
    pub expire_date: Option<Timestamp>,
}

#[model(table = "g_entertainment_tracker_type")]
pub struct EntertainmentType {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: String,
    pub desc: Option<String>,
}

#[model(table = "g_entertainment_tracker")]
pub struct EntertainmentEntry {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub type_id: Uuid,
    pub franchise_title: Option<String>,
    pub entry_title: String,
    pub season: Option<String>,
    pub year: Option<String>,
    pub status_publication: Option<String>,
    pub status_dl: Option<String>,
    pub link_dl: Option<String>,
    pub last_mark: Option<String>,
}

#[model(table = "k_m_universes")]
pub struct Universe {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: String,
    pub desc: Option<String>,
}

#[model(table = "k_m_attributes")]
pub struct Attribute {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: String,
    pub desc: Option<String>,
}

#[model(table = "k_m_characters")]
pub struct Character {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: String,
    pub weapon: Option<String>,
    pub release_version: Option<String>,
    pub universe_id: Uuid,
    pub attribute_id: Uuid,
}

#[model(table = "n_gacha_items")]
pub struct GachaItem {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: Option<String>,
    pub rarity: Option<i32>,
    pub image_url: Option<String>,
    pub video_url: Option<String>,
}

#[model(table = "n_gacha_banners")]
pub struct GachaBanner {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub name: Option<String>,
    pub soft_pity_start: Option<i32>,
    pub hard_pity_start: Option<i32>,
    pub uprate5: Option<Decimal>,
    pub uprate4: Option<Decimal>,
}

#[model(table = "n_gacha_banner_items")]
pub struct GachaBannerItem {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub banner_id: Uuid,
    pub item_id: Uuid,
}

#[model(table = "n_gacha_user_pity")]
pub struct GachaPity {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub user_id: Uuid,
    #[default]
    pub pity5: i32,
    #[default]
    pub pity4: i32,
    #[default]
    pub guarantee5: i32,
}

#[model(table = "n_gacha_user_history")]
pub struct GachaHistory {
    pub id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    pub deleted_by: Option<String>,
    pub user_id: Uuid,
    pub item_id: Uuid,
    pub name: Option<String>,
    pub rarity: Option<i32>,
    pub obtained_at: Timestamp,
}

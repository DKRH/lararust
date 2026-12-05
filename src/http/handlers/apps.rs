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


include!("apps/passbank.rs");
include!("apps/todos.rs");
include!("apps/entertainment.rs");
include!("apps/universes.rs");
include!("apps/attributes.rs");
include!("apps/characters.rs");
include!("apps/short_urls.rs");
include!("apps/gacha.rs");
include!("apps/notes.rs");

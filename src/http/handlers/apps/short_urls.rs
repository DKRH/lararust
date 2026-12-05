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
list_api!(
    list_short_urls,
    ShortUrl,
    "e_url_shortener",
    ["original_url", "shorten_url"]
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

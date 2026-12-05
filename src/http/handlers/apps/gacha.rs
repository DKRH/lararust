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
#[laravel::input(fills = GachaBanner)]
#[validate(authenticated)]
pub struct GachaBannerInput {
    name: Option<String>,
    soft_pity_start: Option<i32>,
    hard_pity_start: Option<i32>,
    uprate5: Option<laravel::numeric::Decimal>,
    uprate4: Option<laravel::numeric::Decimal>,
}

#[laravel::input(fills = GachaItem)]
#[validate(authenticated)]
pub struct GachaItemInput {
    name: Option<String>,
    rarity: Option<i32>,
    image_url: Option<String>,
    video_url: Option<String>,
}
list_api!(list_gacha_banners, GachaBanner, "n_gacha_banners", ["name"]);
list_api!(list_gacha_items, GachaItem, "n_gacha_items", ["name"]);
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

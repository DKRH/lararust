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
list_api!(
    list_characters,
    Character,
    "k_m_characters",
    ["name", "weapon", "release_version"]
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

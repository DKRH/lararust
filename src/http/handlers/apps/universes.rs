resource_page!(
    universes,
    "Universes",
    "/api/k-universe",
    [{ "key": "name", "label": "Name" }, { "key": "desc", "label": "Description" }],
    [{ "key": "name", "label": "Name", "required": true }, { "key": "desc", "label": "Description" }],
    "Search..."
);
#[laravel::input(fills = Universe)]
#[validate(authenticated)]
pub struct UniverseInput {
    #[validate(required, max_length(255))]
    name: String,
    desc: Option<String>,
}
list_api!(list_universes, Universe, "k_m_universes", ["name", "desc"]);
resource_mutations!(
    store_universe,
    update_universe,
    remove_universe,
    restore_universe,
    delete_universe_forever,
    Universe,
    UniverseInput
);

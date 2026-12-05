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

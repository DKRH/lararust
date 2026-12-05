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
#[laravel::input(fills = PassbankEntry)]
#[validate(authenticated)]
pub struct PassbankInput {
    #[validate(required, max_length(255))]
    title: String,
    username: Option<String>,
    password: Option<String>,
    note: Option<String>,
}
list_api!(
    list_passbank,
    PassbankEntry,
    "b_passbank",
    ["title", "username", "note"]
);
resource_mutations!(
    store_passbank,
    update_passbank,
    remove_passbank,
    restore_passbank,
    delete_passbank_forever,
    PassbankEntry,
    PassbankInput
);

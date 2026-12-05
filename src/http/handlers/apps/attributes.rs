resource_page!(
    attributes,
    "Attributes",
    "/api/k-attribute",
    [{ "key": "name", "label": "Name" }, { "key": "desc", "label": "Description" }],
    [{ "key": "name", "label": "Name", "required": true }, { "key": "desc", "label": "Description" }],
    "Search..."
);
list_api!(list_attributes, Attribute, "k_m_attributes", ["name", "desc"]);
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

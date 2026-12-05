pub async fn todos() -> Page {
    inertia::render("Apps/Todos", ())
}
#[laravel::input(fills = Todo)]
#[validate(authenticated)]
pub struct TodoInput {
    #[validate(required, max_length(255))]
    name: String,
    #[serde(default)]
    is_complete: bool,
}
list_api!(list_todos, Todo, "c_todos", ["name"]);
resource_mutations!(
    store_todo,
    update_todo,
    remove_todo,
    restore_todo,
    delete_todo_forever,
    Todo,
    TodoInput
);

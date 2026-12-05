pub async fn notes() -> Page {
    inertia::render("Apps/Notes", ())
}
pub async fn list_note_labels(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<NoteLabel>>> {
    Ok(Json(
        NoteLabel::query()
            .filter(NoteLabel::deleted_at.is_null() & NoteLabel::created_by.eq(user.id.to_string()))
            .order_by(NoteLabel::name)
            .get()
            .await?,
    ))
}

#[laravel::input(fills = Note)]
#[validate(authenticated)]
pub struct NoteInput {
    #[serde(default)]
    title: String,
    content: Option<String>,
    #[serde(default = "default_note_color")]
    color: String,
}

fn default_note_color() -> String {
    "bg-zinc-900".to_owned()
}

#[laravel::input]
#[validate(authenticated)]
pub struct NoteLabelInput {
    label_id: laravel::str::Uuid,
}

pub async fn list_notes(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ListFilters>,
) -> laravel::Result<Json<Vec<Note>>> {
    let view = filters.view.as_deref().unwrap_or("notes");
    let mut query = Note::query().filter(Note::created_by.eq(user.id.to_string()));
    query = match view {
        "trash" => query.filter(Note::is_trashed.eq(true)),
        "archive" => query.filter(Note::is_archived.eq(true) & Note::is_trashed.eq(false)),
        _ => query.filter(Note::is_archived.eq(false) & Note::is_trashed.eq(false)),
    };
    if let Some(search) = filters.search.as_deref().filter(|value| !value.trim().is_empty()) {
        query = query.filter(col("title").contains(search) | col("content").contains(search));
    }
    if let Some(before) = filters.before {
        query = query.filter(Note::created_at.lt(before));
    }
    Ok(Json(query
            .order_by(Note::is_pinned.desc())
            .order_by(Note::updated_at.desc())
            .limit(filters.limit.unwrap_or(50).clamp(1, 100))
            .get()
            .await?))
}

pub async fn list_note_assignments(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<NoteLabelAssignment>>> {
    let assignments = NoteLabelAssignment::query()
        .filter(NoteLabelAssignment::created_by.eq(user.id.to_string()) & NoteLabelAssignment::deleted_at.is_null())
        .get()
        .await?;
    Ok(Json(assignments))
}

pub async fn store_note(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteInput>,
) -> laravel::Result<Json<Note>> {
    if input.title.trim().is_empty() && input.content.as_deref().unwrap_or_default().trim().is_empty() {
        return Err(laravel::abort_with(400, "A title or note content is required"));
    }
    let owner = user.id.to_string();
    let note = create!(Note {
        title: input.title.trim(),
        content: input.content,
        color: input.color,
        created_by: Some(owner.clone()),
        updated_by: Some(owner),
    }).await?;
    Ok(Json(note))
}

pub async fn update_note(
    mut note: Note,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteInput>,
) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { title: input.title.trim(), content: input.content, color: input.color, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn toggle_note_pin(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_pinned: !note.is_pinned, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn toggle_note_archive(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_archived: !note.is_archived, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn move_note_to_trash(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_trashed: true, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn restore_note(mut note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Note>> {
    ensure_note_owner(&note, &user)?;
    update!(note { is_trashed: false, is_archived: false, updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(note))
}

pub async fn delete_note_forever(note: Note, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<()>> {
    ensure_note_owner(&note, &user)?;
    note.delete().await?;
    Ok(Json(()))
}

pub async fn add_note_label(
    note: Note,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteLabelInput>,
) -> laravel::Result<Json<NoteLabelAssignment>> {
    ensure_note_owner(&note, &user)?;
    let label = NoteLabel::find(input.label_id).await?.or_abort(404)?;
    ensure_label_owner(&label, &user)?;
    let owner = user.id.to_string();
    let assignment = create!(NoteLabelAssignment {
        note_id: note.id,
        label_id: label.id,
        created_by: Some(owner.clone()),
        updated_by: Some(owner),
    }).await?;
    Ok(Json(assignment))
}

pub async fn remove_note_label(
    note: Note,
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NoteLabelInput>,
) -> laravel::Result<Json<()>> {
    ensure_note_owner(&note, &user)?;
    NoteLabelAssignment::query()
        .filter(NoteLabelAssignment::note_id.eq(note.id) & NoteLabelAssignment::label_id.eq(input.label_id))
        .delete()
        .await?;
    Ok(Json(()))
}

pub async fn store_note_label(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewNoteLabel>,
) -> laravel::Result<Json<NoteLabel>> {
    let owner = user.id.to_string();
    Ok(Json(create!(NoteLabel {
        name: input.name.trim(),
        created_by: Some(owner.clone()),
        updated_by: Some(owner),
    }).await?))
}

#[laravel::input(fills = NoteLabel)]
#[validate(authenticated)]
pub struct NewNoteLabel {
    #[validate(required, max_length(100))]
    name: String,
}

pub async fn update_note_label(mut label: NoteLabel, Authenticated(user): Authenticated<User>, Valid(input): Valid<NewNoteLabel>) -> laravel::Result<Json<NoteLabel>> {
    ensure_label_owner(&label, &user)?;
    update!(label { name: input.name.trim(), updated_by: Some(user.id.to_string()) }).await?;
    Ok(Json(label))
}

pub async fn delete_note_label(label: NoteLabel, Authenticated(user): Authenticated<User>) -> laravel::Result<Json<()>> {
    ensure_label_owner(&label, &user)?;
    label.delete().await?;
    Ok(Json(()))
}

fn ensure_note_owner(note: &Note, user: &User) -> laravel::Result<()> {
    laravel::abort_unless(note.created_by.as_deref() == Some(user.id.to_string().as_str()), 404)
}

fn ensure_label_owner(label: &NoteLabel, user: &User) -> laravel::Result<()> {
    laravel::abort_unless(label.created_by.as_deref() == Some(user.id.to_string().as_str()), 404)
}

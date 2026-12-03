use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::models::User;

pub async fn edit(Authenticated(_user): Authenticated<User>) -> Page {
    inertia::render("Auth/ChangePassword", ())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<ChangePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    Ok(Redirect::to("/dashboard"))
}

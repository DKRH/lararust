use laravel::auth::{Auth, RedirectIfAuthenticated};
use laravel::hash::Password;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, Inertia, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", ())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn show_register() -> Page {
    inertia::render("Auth/Register", ())
}

pub async fn register(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::to("/dashboard"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}

pub fn guest_routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", show_login);
        route
            .post("/login", login)
            .middleware(Throttle::per_minute(5).bucket("login"));
        route.get("/register", show_register);
        route.post("/register", register);
    });
}

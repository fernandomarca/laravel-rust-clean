use application::Page;
use application::identity::{ListUsersQuery, RegisterUserCommand, RemoveUserCommand, UserSummary};
use infrastructure::identity::UserModel;
use laravel::hash::Password;
use laravel::inertia::{self, Page as InertiaPage, props};
use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::http::actor::actor;
use crate::http::errors::OrHttp;
use crate::use_cases;

const PER_PAGE: u64 = 10;

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}

/// A user to register. Only admins may register users.
#[laravel::input]
#[validate(authenticated)]
#[derive(ToSchema)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    #[schema(max_length = 255)]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    #[schema(format = Email, max_length = 255)]
    pub email: String,
    #[validate(required, password, confirmed)]
    #[schema(value_type = String, format = Password)]
    pub password: Password,
    /// Must repeat `password`; the `confirmed` rule above checks it.
    #[serde(default)]
    #[schema(value_type = String, format = Password)]
    pub password_confirmation: Option<Password>,
    /// `admin` or `member` (the default).
    #[validate(one_of("admin", "member"))]
    pub role: Option<String>,
}

impl NewUser {
    pub fn into_command(self) -> RegisterUserCommand {
        RegisterUserCommand {
            name: self.name,
            email: self.email,
            password: self.password.as_str().to_owned(),
            role: self.role,
        }
    }
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<UserModel>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<InertiaPage> {
    let users = search(&user, &filters).await?;

    Ok(inertia::render("Users/Index", props! { users, filters }))
}

pub async fn create() -> InertiaPage {
    inertia::render("Users/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<UserModel>,
    Valid(input): Valid<NewUser>,
) -> laravel::Result<Redirect> {
    let registered = use_cases::identity::register_user()
        .execute(&actor(&user), input.into_command())
        .await
        .or_http()?;

    inertia::flash("toast", format!("User {} registered.", registered.name))?;

    Ok(redirect!(index))
}

pub async fn destroy(
    Authenticated(user): Authenticated<UserModel>,
    Params(id): Params<Uuid>,
) -> laravel::Result<Redirect> {
    let removed = use_cases::identity::remove_user()
        .execute(&actor(&user), RemoveUserCommand { user_id: id })
        .await
        .or_http()?;

    inertia::flash("toast", format!("User {} removed.", removed.name))?;

    Ok(redirect!(index))
}

/// Runs the list use case and renders its page with the framework's pagination links.
pub async fn search(user: &UserModel, filters: &UserFilters) -> laravel::Result<Paginator<UserSummary>> {
    let page = use_cases::identity::list_users()
        .execute(
            &actor(user),
            ListUsersQuery {
                search: filters.search.clone(),
                page: pagination::current_page(),
                per_page: PER_PAGE,
            },
        )
        .await
        .or_http()?;

    Ok(to_paginator(page).appends(filters))
}

pub fn to_paginator<T>(page: Page<T>) -> Paginator<T> {
    Paginator::new(page.items, page.total, page.per_page, page.current_page)
}

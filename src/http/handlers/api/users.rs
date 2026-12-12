use application::identity::{RegisterUserOutput, RemoveUserCommand, UserSummary};
use infrastructure::identity::UserModel;
use laravel::http::{Created, NoContent};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use uuid::Uuid;

use crate::http::actor::actor;
use crate::http::errors::OrHttp;
use crate::http::handlers::users::{self, NewUser, UserFilters};
use crate::http::openapi::{CodedErrorResponse, ErrorResponse, PaginatedResponse, ValidationErrorResponse};
use crate::use_cases;

/// List users
///
/// Ten users per page, ordered by name. `search` matches names and emails, ignoring case.
#[utoipa::path(
    get,
    path = "/api/users",
    operation_id = "users.index",
    tag = "users",
    security(("bearer" = [])),
    params(
        ("search" = Option<String>, Query, description = "Part of a name or email, up to 100 characters"),
        ("page" = Option<u64>, Query, description = "Page number, from 1"),
    ),
    responses(
        (status = 200, description = "One page of users", body = PaginatedResponse<UserSummary>),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
    )
)]
pub async fn index(
    Authenticated(user): Authenticated<UserModel>,
    Query(filters): Query<UserFilters>,
) -> laravel::Result<Json<Paginator<UserSummary>>> {
    Ok(Json(users::search(&user, &filters).await?))
}

/// Register a user
///
/// Admins only.
#[utoipa::path(
    post,
    path = "/api/users",
    operation_id = "users.store",
    tag = "users",
    security(("bearer" = [])),
    request_body = NewUser,
    responses(
        (status = 201, description = "User registered", body = RegisterUserOutput),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 403, description = "Only admins register users (`forbidden`)", body = CodedErrorResponse),
        (status = 422, description = "Invalid input or email already taken", body = ValidationErrorResponse),
    )
)]
pub async fn store(
    Authenticated(user): Authenticated<UserModel>,
    Valid(input): Valid<NewUser>,
) -> laravel::Result<Created<RegisterUserOutput>> {
    let registered = use_cases::identity::register_user()
        .execute(&actor(&user), input.into_command())
        .await
        .or_http()?;

    Ok(Created(registered))
}

/// Remove a user
///
/// Admins only, and never themselves.
#[utoipa::path(
    delete,
    path = "/api/users/{user}",
    operation_id = "users.destroy",
    tag = "users",
    security(("bearer" = [])),
    params(("user" = Uuid, Path, description = "The user's id")),
    responses(
        (status = 204, description = "User removed"),
        (status = 401, description = "Missing or invalid token", body = ErrorResponse),
        (status = 403, description = "Not an admin (`forbidden`), or removing oneself (`identity.cannot_remove_self`)", body = CodedErrorResponse),
        (status = 404, description = "No user has this id (`not_found`)", body = CodedErrorResponse),
    )
)]
pub async fn destroy(
    Authenticated(user): Authenticated<UserModel>,
    Params(id): Params<Uuid>,
) -> laravel::Result<NoContent> {
    use_cases::identity::remove_user()
        .execute(&actor(&user), RemoveUserCommand { user_id: id })
        .await
        .or_http()?;

    Ok(NoContent)
}

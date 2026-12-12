//! The identity context's `/api` handlers, and the part of the OpenAPI document they describe.

pub mod users;
// lrc:handlers

use application::identity::{RegisterUserOutput, UserSummary};

/// The identity context's operations, merged into `openapi::document()`.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        users::index,
        users::store,
        users::destroy,
        // lrc:paths
    ),
    components(schemas(
        RegisterUserOutput,
        UserSummary,
        // lrc:schemas
    )),
    tags(
        (name = "users", description = "Registering, listing and removing users (identity context)"),
        // lrc:tags
    )
)]
pub struct Api;

//! The OpenAPI document for the `/api` routes, served by `handlers::api_spec` and
//! `handlers::api_docs`. Every `/api` route must appear in `paths` (`tests/openapi.rs`).

use std::collections::BTreeMap;

use application::identity::{RegisterUserOutput, UserSummary};
// lrc:skip:start
use application::sales::{OrderLineOutput, OrderOutput, OrderSummary};
// lrc:skip:end
use serde::Serialize;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi, ToSchema};

use crate::http::handlers::api;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Clean Architecture API",
        description = "Bearer tokens come from `POST /api/tokens`."
    ),
    paths(
        api::version::show,
        api::tokens::store,
        api::tokens::destroy,
        api::users::index,
        api::users::store,
        api::users::destroy,
        // lrc:skip:start
        api::orders::index,
        api::orders::store,
        api::orders::show,
        api::order_lines::store,
        api::order_placements::store,
        api::order_cancellations::store,
        // lrc:skip:end
    ),
    components(schemas(
        RegisterUserOutput,
        UserSummary,
        // lrc:skip:start
        OrderOutput,
        OrderLineOutput,
        OrderSummary,
        // lrc:skip:end
    )),
    modifiers(&BearerToken),
    tags(
        (name = "tokens", description = "Issuing and revoking API tokens"),
        (name = "users", description = "Registering, listing and removing users (identity context)"),
        // lrc:skip:start
        (name = "orders", description = "Drafting, filling, placing and cancelling orders (sales context)"),
        // lrc:skip:end
    )
)]
pub struct ApiDoc;

struct BearerToken;

impl Modify for BearerToken {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi
            .components
            .get_or_insert_with(Default::default)
            .add_security_scheme(
                "bearer",
                SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
            );
    }
}

/// The framework's paginator, as it serializes to JSON.
#[derive(Serialize, ToSchema)]
pub struct PaginatedResponse<T: ToSchema> {
    pub data: Vec<T>,
    pub current_page: u64,
    pub per_page: u64,
    pub total: u64,
    pub last_page: u64,
    pub from: Option<u64>,
    pub to: Option<u64>,
    pub path: String,
    pub first_page_url: String,
    pub last_page_url: String,
    pub prev_page_url: Option<String>,
    pub next_page_url: Option<String>,
    pub links: Vec<PaginationLink>,
}

#[derive(Serialize, ToSchema)]
pub struct PaginationLink {
    pub url: Option<String>,
    /// May contain HTML entities, such as `&laquo; Previous`.
    pub label: String,
    pub page: Option<u64>,
    pub active: bool,
}

/// The framework's JSON error body, as for `401`, `403`, `404` and `429`.
#[derive(Serialize, ToSchema)]
pub struct ErrorResponse {
    pub message: String,
}

/// A use case error that is not about one input field (`403`, `404`, `409`). `code` is stable
/// across releases, such as `identity.cannot_remove_self`; `message` is for humans.
#[derive(Serialize, ToSchema)]
pub struct CodedErrorResponse {
    pub message: String,
    pub code: String,
}

/// The framework's `422 Unprocessable Content` body.
#[derive(Serialize, ToSchema)]
pub struct ValidationErrorResponse {
    pub message: String,
    pub errors: BTreeMap<String, Vec<String>>,
}

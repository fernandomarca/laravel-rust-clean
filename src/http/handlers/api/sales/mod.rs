//! The sales context's `/api` handlers, and the part of the OpenAPI document they describe.

pub mod order_cancellations;
pub mod order_lines;
pub mod order_placements;
pub mod orders;
// lrc:handlers

use application::sales::{OrderLineOutput, OrderOutput, OrderSummary};

/// The sales context's operations, merged into `openapi::document()`.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        orders::index,
        orders::store,
        orders::show,
        order_lines::store,
        order_placements::store,
        order_cancellations::store,
        // lrc:paths
    ),
    components(schemas(
        OrderOutput,
        OrderLineOutput,
        OrderSummary,
        // lrc:schemas
    )),
    tags(
        (name = "orders", description = "Drafting, filling, placing and cancelling orders (sales context)"),
        // lrc:tags
    )
)]
pub struct Api;

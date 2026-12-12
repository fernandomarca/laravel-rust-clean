//! The sales context's `/api` routes, registered inside the authenticated group.

use laravel::prelude::*;

use crate::http::handlers::api::sales::{order_cancellations, order_lines, order_placements, orders};

pub fn routes(route: &mut Router) {
    route.get("/orders", orders::index);
    route.post("/orders", orders::store);
    route.get("/orders/{order}", orders::show);
    route.post("/orders/{order}/lines", order_lines::store);
    route.post("/orders/{order}/placement", order_placements::store);
    route.post("/orders/{order}/cancellation", order_cancellations::store);
    // lrc:routes
}

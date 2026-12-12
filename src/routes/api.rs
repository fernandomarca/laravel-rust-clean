use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    route.get("/version", api::version::show);

    route.post("/tokens", api::tokens::store);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.delete("/tokens", api::tokens::destroy);

        route.get("/users", api::users::index);
        route.post("/users", api::users::store);
        route.delete("/users/{user}", api::users::destroy);

        // lrc:skip:start
        route.get("/orders", api::orders::index);
        route.post("/orders", api::orders::store);
        route.get("/orders/{order}", api::orders::show);
        route.post("/orders/{order}/lines", api::order_lines::store);
        route.post("/orders/{order}/placement", api::order_placements::store);
        route.post("/orders/{order}/cancellation", api::order_cancellations::store);
        // lrc:skip:end
    });
}

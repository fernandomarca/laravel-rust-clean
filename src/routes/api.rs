use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::handlers::api;

mod identity;
// lrc:skip:start
mod sales;
// lrc:skip:end
// lrc:contexts

pub fn routes(route: &mut Router) {
    route.get("/version", api::version::show);

    route.post("/tokens", api::tokens::store);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.delete("/tokens", api::tokens::destroy);

        identity::routes(route);
        // lrc:skip:start
        sales::routes(route);
        // lrc:skip:end
        // lrc:routes
    });
}

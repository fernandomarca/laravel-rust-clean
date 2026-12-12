//! The identity context's `/api` routes, registered inside the authenticated group.

use laravel::prelude::*;

use crate::http::handlers::api::identity::users;

pub fn routes(route: &mut Router) {
    route.get("/users", users::index);
    route.post("/users", users::store);
    route.delete("/users/{user}", users::destroy);
    // lrc:routes
}

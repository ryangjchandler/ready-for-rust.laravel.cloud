use laravel::prelude::*;

use crate::http::handlers::packages;

pub fn routes(route: &mut Router) {
    route.get("/", packages::index);

    route.fallback(async || laravel::abort(404));
}

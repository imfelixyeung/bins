use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::home;
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/welcome", welcome::show);
    route.get("/", home::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

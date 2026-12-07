use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::graphql;
use crate::http::middleware;

pub fn routes(route: &mut Router) {
    route.get("/", graphql::graphiql);

    route
        .post("/graphql", graphql::graphql_handler)
        .without_middleware::<PreventRequestForgery>()
        .middleware((middleware::rate_limit, middleware::require_json_content));
}

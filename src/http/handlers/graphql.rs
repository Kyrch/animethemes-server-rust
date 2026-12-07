use std::sync::Arc;

use async_graphql::extensions::apollo_persisted_queries::{ApolloPersistedQueries, LruCacheStorage};
use async_graphql::http::GraphiQLSource;
use async_graphql::{EmptySubscription, Schema};
use async_graphql_axum::{GraphQLBatchRequest, GraphQLResponse};
use laravel::auth::{Auth, EmailVerification, Passwords};
use laravel::axum::Extension;
use laravel::axum::response::{Html, IntoResponse as AxumIntoResponse};
use laravel::container::{Inject, singleton};
use laravel::context;
use laravel::prelude::*;

use crate::graphql::loaders::loaders::RegisterLoaders;
use crate::graphql::mutation::Mutation;
use crate::graphql::query::Query;
use crate::http::middleware::CanBypass;
use crate::models::auth::User;

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

#[derive(Clone)]
pub struct GraphQLSchemas {
    public: AppSchema,
    internal: AppSchema,
}

#[singleton]
pub async fn create_schemas() -> laravel::Result<GraphQLSchemas> {
    let public = Schema::build(Query::default(), Mutation::default(), EmptySubscription)
        .limit_depth(15)
        .limit_complexity(5000)
        .register_loaders(CanBypass(false))
        .extension(ApolloPersistedQueries::new(LruCacheStorage::new(1024)))
        .finish();

    let internal = Schema::build(Query::default(), Mutation::default(), EmptySubscription)
        .register_loaders(CanBypass(true))
        .extension(ApolloPersistedQueries::new(LruCacheStorage::new(256)))
        .finish();

    Ok(GraphQLSchemas { public, internal })
}

pub async fn graphql_handler(
    schemas: Inject<GraphQLSchemas>,
    auth: Auth<User>,
    passwords: Passwords<User>,
    verification: EmailVerification<User>,
    Extension(can_bypass): Extension<CanBypass>,
    req: GraphQLBatchRequest,
) -> laravel::Result<Response> {
    let user = auth.user().await?;

    let schema = if can_bypass.0 {
        &schemas.internal
    } else {
        &schemas.public
    };

    context::add_hidden("actor_id", user.as_ref().map(|user| user.id));

    let request = req
        .into_inner()
        .data(auth)
        .data(user)
        .data(can_bypass)
        .data(Arc::new(passwords))
        .data(Arc::new(verification));

    let response = GraphQLResponse::from(schema.execute_batch(request).await);

    Ok(laravel::http::IntoResponse::into_response(
        AxumIntoResponse::into_response(response),
    ))
}

pub async fn graphiql() -> Html<String> {
    Html(GraphiQLSource::build().endpoint("/graphql").finish())
}

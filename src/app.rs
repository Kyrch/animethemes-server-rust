use laravel::foundation::ApplicationBuilder;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia};
use laravel_sortable::SortableServiceProvider;

use crate::auth::user_provider::UserProviderWithRoles;
use crate::config::media::MediaConfig;
use crate::http::handlers::verification;
use crate::http::middleware::{self, HandleInertiaRequests, example_middleware};
use crate::models::auth::{Role, User};
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<UserProviderWithRoles>();
        })
        .with_routing(|routing, config| {
            let media = config.section::<MediaConfig>().clone();

            routing
                .web(routes::graphql::routes)
                .routes(move |route| {
                    routes::streams::routes(route, &media);
                })
                .routes(|route| {
                    route.get("/verify-email/{id}/{hash}", verification::verify);
                })
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .prepend(middleware::trusted_origin)
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests))
                        .append(example_middleware);
                })
                .append(middleware::require_user_agent);
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(8).max(72).mixed_case().numbers().symbols());
        })
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, Role>());
            providers.add(SortableServiceProvider);
        })
}

pub fn create() -> Application {
    configure().create()
}

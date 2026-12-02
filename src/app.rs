use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::layer;
use laravel::inertia::props;
use laravel::prelude::*;
use laravel::{Application, inertia, model};
use serde_json::json;

use crate::http::handlers::features::errors::http_exceptions::SimulatedServerError;
use crate::http::middleware::{HandleInertiaRequests, handle_appearance, route_query_as_get, throttle_requests};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.prepend(layer(route_query_as_get()));

            // The frontend reads these before the page renders, so they stay readable...
            middleware.replace(EncryptCookies::except(["appearance", "sidebar_state"]));

            middleware.web(|web| {
                web.prepend(throttle_requests)
                    .append(handle_appearance)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            errors.render(|error: &SimulatedServerError, request, status| {
                let page = request.inertia()?.render(
                    "ErrorPage",
                    props! { error => json!({ "status": status.as_u16(), "message": error.to_string() }) },
                );

                Some((status, page).into_response())
            });

            errors.respond(|response, _error, request| {
                if response.status() == 419 && request.header("X-Inertia").is_some() {
                    return Redirect::back()
                        .status(303)
                        .with("status", "The page expired. Please try again.")
                        .into_response();
                }

                response
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

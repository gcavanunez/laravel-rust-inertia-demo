use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::Method;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::features::{data_loading, errors, events, forms, http, navigation, state};
use crate::http::handlers::{contacts, dashboard, organizations, session};
use crate::http::middleware::throttle_broadcasts;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/login");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.post("/logout", session::destroy).middleware(Authenticate);

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            resource!(contacts);
            resource!(contacts::notes::{store});
            route.post("/contacts/{contact}/favorite", contacts::favorite::store);
            resource!(organizations::{index, show, update});

            route.prefix("/features").group(|route| {
                route.prefix("/forms").group(form_routes);
                route.prefix("/navigation").group(navigation_routes);
                route.prefix("/data-loading").group(data_loading_routes);
                route.prefix("/prefetching").group(prefetching_routes);
                route.prefix("/state").group(state_routes);
                route.prefix("/layouts").group(layout_routes);
                route.prefix("/events").group(event_routes);
                route.prefix("/errors").group(error_routes);
                route.prefix("/http").group(http_routes);
            });
        });

    route.fallback(async || laravel::abort(404));
}

fn form_routes(route: &mut Router) {
    route.inertia("/use-form", "Features/Forms/UseForm");
    route.post("/use-form", forms::use_form::store);

    route.inertia("/form-component", "Features/Forms/FormComponent");
    route.post("/form-component", forms::form_component::store);

    route.inertia("/file-uploads", "Features/Forms/FileUploads");
    route.post("/file-uploads", forms::file_uploads::store);

    route.inertia("/validation", "Features/Forms/Validation");
    route.post("/validation", forms::validation::store);
    route.post("/validation/secondary", forms::secondary_validation::store);

    route.inertia("/precognition", "Features/Forms/Precognition");
    route.post("/precognition", forms::precognition::store);

    route.get("/optimistic-updates", forms::optimistic_updates::show);
    route.post("/optimistic-toggle/{contact}", forms::optimistic_toggles::store);

    route.inertia("/use-form-context", "Features/Forms/UseFormContext");

    route.inertia("/dotted-keys", "Features/Forms/DottedKeys");
    route.post("/dotted-keys", forms::dotted_keys::store);

    route.get("/wayfinder", forms::wayfinder::show);
}

fn navigation_routes(route: &mut Router) {
    route.get("/links", navigation::links::show);
    route.on(
        &[Method::POST, Method::PUT, Method::PATCH, Method::DELETE],
        "/links",
        navigation::links::store,
    );

    route.get("/preserve-state", navigation::preserve_state::show);
    route.get("/preserve-scroll", navigation::preserve_scroll::show);
    route.inertia("/view-transitions", "Features/Navigation/ViewTransitions");

    route.get("/history-management", navigation::history_management::show);
    route.post("/history-management", navigation::history_management::store);

    route.get("/async-requests", navigation::async_requests::show);
    route.get("/async-slow", navigation::slow_async_requests::show);

    route.get("/manual-visits", navigation::manual_visits::show);

    route.get("/redirects", navigation::redirects::show);
    route.post("/redirects/back", navigation::redirects::back::store);
    route.post("/redirects/to-route", navigation::redirects::to_route::store);
    route.post("/redirects/external", navigation::redirects::external::store);

    route.get("/scroll-management", navigation::scroll_management::show);

    route.get("/instant-visits", navigation::instant_visits::show);
    route.get("/instant-visit-target", navigation::instant_visit_target::show);

    // QUERY requests arrive here as GET, as `route_query_as_get` describes...
    route.get("/query-visits", navigation::query_visits::show);

    route.get("/url-fragments", navigation::url_fragments::show);
    route.on(
        &[Method::GET, Method::POST],
        "/url-fragments/redirect-hash",
        navigation::url_fragments::redirect_hash::show,
    );
    route.get(
        "/url-fragments/preserve-target",
        navigation::url_fragments::preserve_target::show,
    );
    route.get(
        "/url-fragments/preserve-redirect",
        navigation::url_fragments::preserve_redirect::show,
    );
}

fn data_loading_routes(route: &mut Router) {
    route.get("/deferred-props", data_loading::deferred_props::show);
    route.get("/partial-reloads", data_loading::partial_reloads::show);
    route.get("/infinite-scroll", data_loading::infinite_scroll::show);
    route.get("/when-visible", data_loading::when_visible::show);
    route.get("/polling", data_loading::polling::show);
    route.get("/prop-merging", data_loading::prop_merging::show);
    route.get("/once-props/{page?}", data_loading::once_props::show);
    route.get("/optional-props", data_loading::optional_props::show);

    route.get("/big-integers", data_loading::big_integers::show);
    route.post("/big-integers", data_loading::big_integers::store);

    route.get("/live-props", data_loading::live_props::show);
    route.middleware(throttle_broadcasts).group(|route| {
        route.post("/live-props/votes", data_loading::live_props::votes::store);
        route.post("/live-props/reactions", data_loading::live_props::reactions::store);
        route.post("/live-props/ticks", data_loading::live_props::ticks::store);
    });
}

fn prefetching_routes(route: &mut Router) {
    route.inertia("/link-prefetch", "Features/Prefetching/LinkPrefetch");
    route.inertia("/stale-while-revalidate", "Features/Prefetching/StaleWhileRevalidate");
    route.inertia("/manual-prefetch", "Features/Prefetching/ManualPrefetch");
    route.inertia("/cache-management", "Features/Prefetching/CacheManagement");
}

fn state_routes(route: &mut Router) {
    route.inertia("/remember", "Features/State/Remember");

    route.inertia("/flash-data", "Features/State/FlashData");
    route.post("/flash-data", state::flash_data::store);
    route.post("/flash-data/error", state::flash_data::error::store);
    route.post("/flash-data/warning", state::flash_data::warning::store);

    route.inertia("/shared-props", "Features/State/SharedProps");
}

fn layout_routes(route: &mut Router) {
    route.inertia("/persistent-layouts", "Features/Layouts/PersistentLayouts");
    route.inertia(
        "/persistent-layouts/page-2",
        "Features/Layouts/PersistentLayoutsPageTwo",
    );
    route.inertia("/nested-layouts", "Features/Layouts/NestedLayouts");
    route.inertia("/head", "Features/Layouts/Head");
    route.inertia("/layout-props", "Features/Layouts/LayoutProps");
}

fn event_routes(route: &mut Router) {
    route.inertia("/global-events", "Features/Events/GlobalEvents");
    route.post("/global-events/action", events::global_events::store);

    route.inertia("/once-events", "Features/Events/OnceEvents");
    route.post("/once-events/action", events::once_events::store);

    route.inertia("/visit-callbacks", "Features/Events/VisitCallbacks");
    route.post("/visit-callbacks/action", events::visit_callbacks::store);

    route.inertia("/progress", "Features/Events/Progress");
    route.get("/progress/slow", events::slow_progress::show);

    route.inertia("/location-event", "Features/Events/LocationEvent");
    route.get("/location-event/deploy", events::deploys::show);
}

fn error_routes(route: &mut Router) {
    route.inertia("/http-exceptions", "Features/Errors/HttpExceptions");
    route.get("/http-exceptions/{status}", errors::http_exceptions::show);

    route.inertia("/network-errors", "Features/Errors/NetworkErrors");
}

fn http_routes(route: &mut Router) {
    route.inertia("/use-http", "Features/Http/UseHttp");
    route.post("/use-http/api", http::use_http::store);
}

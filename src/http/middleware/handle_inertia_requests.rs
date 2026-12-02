use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::demo::Demo;
use crate::events::DemoDataReset;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let signed_in = user.is_some();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": user }),
            sidebarOpen => request.cookie("sidebar_state").is_none_or(|state| state == "true"),
            queryMethod => laravel::config().section::<Demo>().query_method,
            status => request.session()?.get::<String>("status"),
            // Live on every page, so an open page notices when the demo data is reset...
            demoResetAt => if signed_in {
                inertia::lazy(async || DemoDataReset::reset_at().await)
                    .live(inertia::on(&DemoDataReset { reset_at: None })?)
            } else {
                inertia::null()
            },
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.expose_shared_prop_keys(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("ErrorPage")
    }
}

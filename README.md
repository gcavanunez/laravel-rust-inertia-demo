# Inertia.js v3 Kitchen Sink, on Laravel Rust

A port of the official [Inertia.js v3 demo](https://github.com/inertiajs/demo-v3) to [Laravel Rust](https://laravel.com/rust). The Vue frontend is the original demo's. The backend, including authentication, the mini CRM, and every feature page's server side, is a Laravel Rust application.

There's also a [Laravel Go port](https://github.com/gcavanunez/laravel-go-inertia-demo) of the same demo.

## Tech Stack

- **Laravel Rust** (beta) with SQLite
- **Inertia.js v3** (`@inertiajs/vue3`)
- **Vue 3** with Composition API and TypeScript
- **Tailwind CSS 4** + shadcn-vue
- **Laravel Reverb**, built into Laravel Rust, for live props
- **Vite+** for building, linting, and formatting (`npm run check`)

## What's Inside

### Mini CRM

Dashboard, contacts, organizations, and notes, behind a session login (`test@example.com` / `password`), in `src/http/handlers/{dashboard,contacts,organizations,session}.rs`.

Logging in works as the original's Fortify setup does: email addresses are lowercased before they're looked up, "remember me" keeps the user logged in, guests return to the page they asked for, and five failed attempts a minute for an email address and IP address lock the form with a `429`.

### Feature Showcase

Every page links to its Vue component and the Rust handler behind it.

| Category | Pages |
| --- | --- |
| **Forms** | useForm, Form Component, File Uploads, Validation, Precognition, Optimistic Updates, useFormContext, Dotted Keys, Wayfinder |
| **Navigation** | Links, Preserve State, Preserve Scroll, View Transitions, History Management, Async Requests, Instant Visits, URL Fragments, Manual Visits, Redirects, Scroll Management, QUERY Visits |
| **Data Loading** | Deferred Props, Partial Reloads, Infinite Scroll, When Visible, Polling, Prop Merging, Optional Props, Once Props, Big Integers, Live Props |
| **Prefetching** | Link Prefetch, Stale While Revalidate, Manual Prefetch, Cache Management |
| **State** | Remember, Flash Data, Shared Props |
| **Layouts** | Persistent Layouts, Nested Layouts, Head Component, Layout Props |
| **Events & Lifecycle** | Global Events, Visit Callbacks, Progress Bar, Inertia.once, Location Event |
| **Error Handling** | HTTP Exceptions, Network Errors |
| **HTTP** | useHttp |

Pages with server logic have a handler module under `src/http/handlers/features/`. Pages without any are registered with `route.inertia(..)` in `src/routes/web.rs`.

## Where Laravel Rust Differs

Most of the demo maps directly onto Laravel Rust. A few pieces of Laravel PHP have no Laravel Rust counterpart yet, so this app builds them:

- **Precognition.** `src/http/precognition.rs` provides a `Precognitive<T>` extractor. It answers `Precognition: true` requests with `204` or `422` and the errors of the fields in `Precognition-Validate-Only`, and otherwise validates like `Valid<T>`.
- **`QUERY` routes.** The router only knows the standard methods, because axum's doesn't support `QUERY` in a release yet ([tokio-rs/axum#3801](https://github.com/tokio-rs/axum/pull/3801) is merged for the next one). So a Tower layer in `src/http/middleware/query_method.rs` routes `QUERY` requests as `GET` before routing and marks them with a `QueryMethod` extension. Handlers read the filters from the body.
- **Wayfinder.** `scripts/wayfinder.mjs` reads `laravel route:list --json` and writes typed route helpers to `resources/js/wayfinder`, one module per Rust handler module, so `app::http::handlers::contacts::show` becomes `show` in `@/wayfinder/contacts`. Vite regenerates them when the Rust routes or handlers change. Model types live in `resources/js/types/models.ts`.
- **Faking a deploy.** Laravel Rust has no per-request asset version, so the location event demo's handler answers with the `409` and `X-Inertia-Version` header a real version mismatch produces.
- **Server errors in debug mode.** Laravel Rust shows its debug page for server failures while `APP_DEBUG` is on, so the HTTP exceptions demo's `500` uses its own error type, which `src/app.rs` renders with the `ErrorPage` component.

## Setup

You need Rust 1.99 or later, Node.js, and the [Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli).

```shell
npm install
cp .env.example .env
laravel key:generate
laravel migrate:fresh --seed
npm run wayfinder
```

## Development

```shell
laravel dev
```

`laravel dev` runs the `dev` script in `package.json` (also runnable as `npm run dev`), which starts the application, a queue worker, the Reverb WebSocket server, and Vite. Unlike a new Laravel Rust application's script, this one includes Reverb, which live props need. Visit `http://127.0.0.1:8000` and log in with the pre-filled credentials.

To replace the demo data without signing anyone out, run `laravel demo:reset`. The scheduler also runs it daily, and open pages notice through the `demoResetAt` live prop.

Some hosts reject the `QUERY` method, such as Laravel Cloud. Set `DEMO_QUERY_METHOD=false` to hide the demos that send it.

## Testing

```shell
cargo test              # feature tests for every page and endpoint
cargo clippy --all-targets
npm run types:check     # vue-tsc
npm run check           # lint and format
```

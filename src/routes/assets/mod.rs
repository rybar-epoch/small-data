//! `/assets/*`: static files embedded in the binary at compile time.

use axum::{Router, http::header, response::IntoResponse, routing::get};

use crate::state::AppState;

#[cfg(test)]
mod tests;

/// htmx 2.0.4, vendored from https://unpkg.com/htmx.org@2.0.4/dist/htmx.min.js
const HTMX_JS: &str = include_str!("htmx.min.js");

/// htmx SSE extension 2.2.4, vendored from
/// https://unpkg.com/htmx-ext-sse@2.2.4/dist/sse.js
const HTMX_EXT_SSE_JS: &str = include_str!("htmx-ext-sse.js");

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/assets/htmx-ext-sse.js", get(htmx_ext_sse_js))
        .route("/assets/htmx.min.js", get(htmx_js))
}

/// GET /assets/htmx.min.js
async fn htmx_js() -> impl IntoResponse {
    javascript(HTMX_JS)
}

/// GET /assets/htmx-ext-sse.js
async fn htmx_ext_sse_js() -> impl IntoResponse {
    javascript(HTMX_EXT_SSE_JS)
}

fn javascript(source: &'static str) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        source,
    )
}

//! Helpers shared by the route tests (`src/routes/*/tests.rs`).

use axum::{Router, body::Body, http::Request, http::StatusCode};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{routes, state::AppState};

/// An app using `db`, as `main` builds it. Tests get `db` from
/// `#[sqlx::test]`: a fresh, migrated database for each test.
pub async fn app(db: PgPool) -> Router {
    routes::router(AppState::new(db).await.unwrap())
}

/// Send one request to `app` and return the status and body text.
/// `app` is cloned, so state persists across calls with the same app.
pub async fn send(app: &Router, method: &str, uri: &str) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

//! Helpers shared by the route tests (`src/routes/*/tests.rs`).

use axum::{Router, body::Body, http::Request, http::StatusCode};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{counter_store::CounterStore, routes, state::AppState};

/// An app using `db`, as `main` builds it. Tests get `db` from
/// `#[sqlx::test]`: a fresh, migrated database for each test.
pub async fn app(db: PgPool) -> Router {
    app_with(CounterStore::Postgres(db)).await
}

/// An app keeping N in memory, as `main` builds it with
/// `COUNTER_STORE=memory`. Needs no database.
pub async fn app_in_memory() -> Router {
    app_with(CounterStore::memory()).await
}

async fn app_with(counter_store: CounterStore) -> Router {
    routes::router(AppState::new(counter_store).await.unwrap())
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

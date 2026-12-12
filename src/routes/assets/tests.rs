use axum::http::StatusCode;

use sqlx::PgPool;

use crate::test_support::{app, send};

#[sqlx::test]
async fn serves_vendored_htmx(db: PgPool) {
    let (status, body) = send(&app(db).await, "GET", "/assets/htmx.min.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, include_str!("htmx.min.js"));
}

#[sqlx::test]
async fn serves_vendored_htmx_sse_extension(db: PgPool) {
    let (status, body) = send(&app(db).await, "GET", "/assets/htmx-ext-sse.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, include_str!("htmx-ext-sse.js"));
}

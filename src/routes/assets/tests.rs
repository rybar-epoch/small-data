use axum::http::StatusCode;

use crate::test_support::{app, send};

#[tokio::test]
async fn serves_vendored_htmx() {
    let (status, body) = send(&app(), "GET", "/assets/htmx.min.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, include_str!("htmx.min.js"));
}

#[tokio::test]
async fn serves_vendored_htmx_sse_extension() {
    let (status, body) = send(&app(), "GET", "/assets/htmx-ext-sse.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, include_str!("htmx-ext-sse.js"));
}

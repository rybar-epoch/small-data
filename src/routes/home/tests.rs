use axum::http::StatusCode;

use crate::test_support::{app, send};

#[tokio::test]
async fn page_shows_greeting_and_subscribes_to_updates() {
    let (status, body) = send(&app(), "GET", "/").await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(r#"<h1 id="greeting">Hello, World 0!</h1>"#));
    assert!(body.contains(r#"<script src="/assets/htmx.min.js"></script>"#));
    assert!(body.contains(r#"<script src="/assets/htmx-ext-sse.js"></script>"#));
    assert!(body.contains(r#"sse-connect="/counter/events" sse-swap="greeting""#));
}

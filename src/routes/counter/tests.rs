use axum::http::StatusCode;

use crate::test_support::{app, send};

#[tokio::test]
async fn increment_returns_updated_fragment() {
    let app = app();

    let (status, body) = send(&app, "POST", "/counter/increment").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"<h1 id="greeting">Hello, World 1!</h1>"#);

    let (_, body) = send(&app, "POST", "/counter/increment").await;
    assert_eq!(body, r#"<h1 id="greeting">Hello, World 2!</h1>"#);

    // The home page sees the same counter.
    let (_, body) = send(&app, "GET", "/").await;
    assert!(body.contains("Hello, World 2!"));
}

#[tokio::test]
async fn increment_rejects_get() {
    let (status, _) = send(&app(), "GET", "/counter/increment").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}

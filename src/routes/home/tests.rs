use axum::http::StatusCode;

use sqlx::PgPool;

use crate::test_support::{app, send};

#[sqlx::test]
async fn page_shows_greeting_and_subscribes_to_updates(db: PgPool) {
    let (status, body) = send(&app(db).await, "GET", "/").await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(
        r#"<h1 id="greeting">Welcome to <code>small-data</code>, here is your data! 0!</h1>"#
    ));
    assert!(body.contains(r#"<script src="/assets/htmx.min.js"></script>"#));
    assert!(body.contains(r#"<script src="/assets/htmx-ext-sse.js"></script>"#));
    assert!(body.contains(r#"sse-connect="/counter/events" sse-swap="greeting""#));
}

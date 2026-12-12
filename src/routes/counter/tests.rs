use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::test_support::{app, send};

#[sqlx::test]
async fn increment_returns_no_content_and_updates_page(db: PgPool) {
    let app = app(db).await;

    let (status, body) = send(&app, "POST", "/counter/increment").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, "");

    send(&app, "POST", "/counter/increment").await;
    let (_, body) = send(&app, "GET", "/").await;
    assert!(body.contains("Hello, World 2!"));
}

#[sqlx::test]
async fn increment_rejects_get(db: PgPool) {
    let (status, _) = send(&app(db).await, "GET", "/counter/increment").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}

#[sqlx::test]
async fn events_sends_current_greeting_then_each_change(db: PgPool) {
    let app = app(db).await;
    let request = Request::get("/counter/events").body(Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/event-stream"
    );

    let mut body = response.into_body();
    let mut next_event = async || {
        let frame = tokio::time::timeout(Duration::from_secs(5), body.frame())
            .await
            .expect("timed out waiting for an event")
            .expect("stream ended")
            .unwrap();
        String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap()
    };

    assert_eq!(
        next_event().await,
        "event: greeting\ndata: <h1 id=\"greeting\">Hello, World 0!</h1>\n\n"
    );

    send(&app, "POST", "/counter/increment").await;
    assert!(next_event().await.contains("Hello, World 1!"));
}

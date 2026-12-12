use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    db,
    test_support::{app, app_in_memory, send},
};

#[sqlx::test]
async fn increment_returns_no_content_and_updates_page(db: PgPool) {
    let app = app(db).await;

    let (status, body) = send(&app, "POST", "/counter/increment").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, "");

    send(&app, "POST", "/counter/increment").await;
    let (_, body) = send(&app, "GET", "/").await;
    assert!(body.contains("here is your data! 2!"));
}

#[tokio::test]
async fn increment_with_memory_store_updates_page() {
    let app = app_in_memory().await;

    let (status, _) = send(&app, "POST", "/counter/increment").await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    send(&app, "POST", "/counter/increment").await;
    let (_, body) = send(&app, "GET", "/").await;
    assert!(body.contains("here is your data! 2!"));
}

/// Pages must follow N from its maximum back to 0, not stay at the maximum.
#[sqlx::test]
async fn increment_wraps_from_max_to_zero_and_updates_page(db: PgPool) {
    db::counter::set(&db, i64::MAX).await.unwrap();
    let app = app(db).await;
    let (_, body) = send(&app, "GET", "/").await;
    assert!(body.contains(&format!("here is your data! {}!", i64::MAX)));

    send(&app, "POST", "/counter/increment").await;
    let (_, body) = send(&app, "GET", "/").await;
    assert!(body.contains("here is your data! 0!"));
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
        "event: greeting\ndata: <h1 id=\"greeting\">Welcome to <code>small-data</code>, here is your data! 0!</h1>\n\n"
    );

    send(&app, "POST", "/counter/increment").await;
    assert!(next_event().await.contains("here is your data! 1!"));
}

/// If a client disconnects while its increment is in progress, the server
/// cancels the handler. The increment must still finish: otherwise the
/// database could change while pages keep showing the old value.
#[sqlx::test]
async fn increment_completes_even_if_the_client_disconnects(db: PgPool) {
    let app = app(db.clone()).await;

    // Hold the counter row, so the increment's UPDATE has to wait for it.
    let mut blocker = db.begin().await.unwrap();
    db::counter::lock(&mut blocker).await.unwrap();

    let request = Request::post("/counter/increment")
        .body(Body::empty())
        .unwrap();
    let in_flight = tokio::spawn(app.clone().oneshot(request));

    // Wait until the UPDATE is blocked on the row: the increment is in
    // progress.
    tokio::time::timeout(Duration::from_secs(5), async {
        while db::waiting_on_locks(&db).await.unwrap() == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the increment never started waiting for the row");

    // The client disconnects: the server drops the handler's future.
    in_flight.abort();
    assert!(in_flight.await.unwrap_err().is_cancelled());

    // Release the row. The UPDATE goes ahead and commits.
    blocker.commit().await.unwrap();

    // The page must catch up with the database.
    let caught_up = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let (_, body) = send(&app, "GET", "/").await;
            if body.contains("here is your data! 1!") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    assert_eq!(db::counter::get(&db).await.unwrap(), 1);
    assert!(
        caught_up.is_ok(),
        "the database says 1, but the page still shows the old value"
    );
}

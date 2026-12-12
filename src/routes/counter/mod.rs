//! `/counter/*`: the server-side counter N, and its live-update stream.

use askama::Template;
use axum::{
    Router,
    extract::State,
    http::StatusCode,
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
};
use tokio_stream::{Stream, StreamExt, wrappers::WatchStream};

use crate::{counter_store, error::AppError, state::AppState};

#[cfg(test)]
mod tests;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/counter/events", get(events))
        .route("/counter/increment", post(increment))
}

/// Fragment: the greeting heading, sent by `events` and embedded in the home
/// page.
#[derive(Template)]
#[template(path = "counter/greeting.html")]
pub struct GreetingTemplate {
    pub count: i64,
}

/// POST /counter/increment : add one to N, wrapping from `i64::MAX` to 0.
///
/// Returns no content: every page, including the one that sent this request,
/// gets the new greeting from `events`. A single source of updates means they
/// arrive in order, so a slow response can't overwrite a newer value.
///
/// The work runs in its own task. If the client disconnects, the server
/// cancels this handler, but the task carries on: otherwise the new value could
/// be stored while the cancelled handler never publishes the new value.
async fn increment(State(state): State<AppState>) -> Result<StatusCode, AppError> {
    tokio::spawn(async move {
        let count = state.counter_store.increment().await?;
        // Concurrent increments can finish out of order: never replace a
        // newer value with an older one.
        state.counter.send_if_modified(|latest| {
            let newer = counter_store::is_newer(count, *latest);
            if newer {
                *latest = count;
            }
            newer
        });
        Ok::<_, AppError>(())
    })
    .await??;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /counter/events : SSE stream of `greeting` events.
///
/// Sends the current greeting on connect, then a new one each time N changes.
/// If N changes several times between sends, only the latest is sent.
async fn events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, askama::Error>>> {
    let stream = WatchStream::new(state.counter.subscribe()).map(|count| {
        let html = GreetingTemplate { count }.render()?;
        Ok(Event::default().event("greeting").data(html))
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

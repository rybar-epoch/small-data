//! `/counter/*`: the server-side counter N.

use std::sync::atomic::Ordering;

use askama::Template;
use axum::{Router, extract::State, response::Html, routing::post};

use crate::{error::AppError, state::AppState};

#[cfg(test)]
mod tests;

pub fn router() -> Router<AppState> {
    Router::new().route("/counter/increment", post(increment))
}

/// Fragment: the greeting heading. Its root element carries `id="greeting"`,
/// the target that htmx swaps.
#[derive(Template)]
#[template(path = "counter/greeting.html")]
pub struct GreetingTemplate {
    pub count: u64,
}

/// POST /counter/increment : add one to N, return the new greeting fragment.
async fn increment(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let count = state.counter.fetch_add(1, Ordering::Relaxed) + 1;
    Ok(Html(GreetingTemplate { count }.render()?))
}

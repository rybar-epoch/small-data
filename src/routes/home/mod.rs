//! `/`: the home page.

use std::sync::atomic::Ordering;

use askama::Template;
use axum::{Router, extract::State, response::Html, routing::get};

use crate::{error::AppError, routes::counter::GreetingTemplate, state::AppState};

#[cfg(test)]
mod tests;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(page))
}

#[derive(Template)]
#[template(path = "home/page.html")]
struct PageTemplate {
    greeting: GreetingTemplate,
}

/// GET / : the full page.
async fn page(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    let count = state.counter.load(Ordering::Relaxed);
    let page = PageTemplate {
        greeting: GreetingTemplate { count },
    };
    Ok(Html(page.render()?))
}

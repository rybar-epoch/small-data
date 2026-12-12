//! One module (directory) per resource. See STYLE.md, "Routes".

mod assets;
mod counter;
mod home;

use axum::Router;

use crate::state::AppState;

/// Every route in the app. Keep the merges in alphabetical order.
pub fn router(state: AppState) -> Router {
    Router::new()
        .merge(assets::router())
        .merge(counter::router())
        .merge(home::router())
        .with_state(state)
}

use std::sync::{Arc, atomic::AtomicU64};

/// State shared by every request. Cloned per request, so every field must be
/// cheap to clone (wrap owned data in `Arc`).
#[derive(Clone, Default)]
pub struct AppState {
    /// The N in "Hello, World N!". Kept in memory: resets on restart.
    pub counter: Arc<AtomicU64>,
}

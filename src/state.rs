use tokio::sync::watch;

/// State shared by every request. Cloned per request, so every field must be
/// cheap to clone (wrap owned data in `Arc`).
#[derive(Clone)]
pub struct AppState {
    /// The N in "Hello, World N!". Kept in memory: resets on restart.
    ///
    /// A watch channel holds the current value and wakes every subscriber
    /// (each open SSE stream) when it changes. `watch::Sender` is already a
    /// shared handle, so cloning it is cheap and every clone sees the same
    /// value.
    pub counter: watch::Sender<u64>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            counter: watch::Sender::new(0),
        }
    }
}

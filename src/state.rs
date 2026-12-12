use tokio::sync::watch;

use crate::counter_store::CounterStore;

/// State shared by every request. Cloned per request, so every field must be
/// cheap to clone (wrap owned data in `Arc`).
#[derive(Clone)]
pub struct AppState {
    /// Where N is stored: the database or memory, chosen at startup. The
    /// source of truth for N.
    pub counter_store: CounterStore,

    /// The latest known value of N, for live updates. `counter_store` is the
    /// source of truth; this is updated after each change is written there.
    ///
    /// A watch channel holds the current value and wakes every subscriber
    /// (each open SSE stream) when it changes. `watch::Sender` is a shared
    /// handle, so clones see the same value.
    ///
    /// This assumes one server process. With several, each would only see
    /// its own changes, and they'd need Postgres LISTEN/NOTIFY instead.
    pub counter: watch::Sender<i64>,
}

impl AppState {
    /// State for an app storing N in `counter_store`. A `Postgres` store's
    /// database must already be migrated.
    pub async fn new(counter_store: CounterStore) -> Result<Self, sqlx::Error> {
        let count = counter_store.get().await?;
        Ok(Self {
            counter_store,
            counter: watch::Sender::new(count),
        })
    }
}

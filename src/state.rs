use sqlx::PgPool;
use tokio::sync::watch;

use crate::db;

/// State shared by every request. Cloned per request, so every field must be
/// cheap to clone (wrap owned data in `Arc`).
#[derive(Clone)]
pub struct AppState {
    /// The database connection pool. A shared handle: clones use the same
    /// pool.
    pub db: PgPool,

    /// The latest known value of N, for live updates. The database is the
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
    /// State for an app using `db`, which must already be migrated.
    pub async fn new(db: PgPool) -> Result<Self, sqlx::Error> {
        let count = db::counter::get(&db).await?;
        Ok(Self {
            db,
            counter: watch::Sender::new(count),
        })
    }
}

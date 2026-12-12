//! Where the counter N is stored: in PostgreSQL or in memory, chosen at
//! startup with `COUNTER_STORE`.

use std::sync::{
    Arc,
    atomic::{AtomicI64, Ordering},
};

use sqlx::PgPool;

use crate::db;

/// The storage behind the counter. Cheap to clone: both variants are shared
/// handles, so clones see the same value.
#[derive(Clone)]
pub enum CounterStore {
    /// In the database. Survives restarts and is the default.
    Postgres(PgPool),
    /// In this process's memory. Starts at 0 and is lost when the server
    /// stops, but needs no database.
    Memory(Arc<AtomicI64>),
}

impl CounterStore {
    /// A new in-memory store, starting at 0.
    pub fn memory() -> Self {
        Self::Memory(Arc::new(AtomicI64::new(0)))
    }

    /// The current value of N. Only the `Postgres` store can fail.
    pub async fn get(&self) -> Result<i64, sqlx::Error> {
        match self {
            Self::Postgres(db) => db::counter::get(db).await,
            Self::Memory(n) => Ok(n.load(Ordering::SeqCst)),
        }
    }

    /// Add one to N and return the new value. Atomic: concurrent calls each
    /// get a different value. Only the `Postgres` store can fail.
    pub async fn increment(&self) -> Result<i64, sqlx::Error> {
        match self {
            Self::Postgres(db) => db::counter::increment(db).await,
            Self::Memory(n) => Ok(n.fetch_add(1, Ordering::SeqCst) + 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CounterStore;

    #[tokio::test]
    async fn memory_starts_at_zero() {
        assert_eq!(CounterStore::memory().get().await.unwrap(), 0);
    }

    #[tokio::test]
    async fn memory_concurrent_increments_each_get_a_different_value() {
        let store = CounterStore::memory();
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..50 {
            let store = store.clone();
            tasks.spawn(async move { store.increment().await.unwrap() });
        }

        let mut values = tasks.join_all().await;
        values.sort();
        assert_eq!(values, (1..=50).collect::<Vec<i64>>());
        assert_eq!(store.get().await.unwrap(), 50);
    }
}

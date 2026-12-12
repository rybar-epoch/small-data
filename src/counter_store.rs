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

    /// Add one to N and return the new value, wrapping from `i64::MAX` to 0.
    /// Atomic: concurrent calls each get a different value. Only the
    /// `Postgres` store can fail.
    pub async fn increment(&self) -> Result<i64, sqlx::Error> {
        match self {
            Self::Postgres(db) => db::counter::increment(db).await,
            Self::Memory(n) => {
                let next = |n: i64| n.checked_add(1).unwrap_or(0);
                // The closure always returns Some, so this never fails.
                let old = n
                    .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| Some(next(n)))
                    .unwrap_or_else(|n| n);
                Ok(next(old))
            }
        }
    }
}

/// Whether N value `count` came after `latest`, allowing for N wrapping from
/// `i64::MAX` to 0.
///
/// Concurrent increments can finish out of order, so live updates use this to
/// never replace a newer value with an older one. A plain `count > latest`
/// would reject the 0 after a wrap, and pages would stay stuck at the maximum.
///
/// N cycles through 0..=i64::MAX, 2^63 values. `count` is newer if it's less
/// than half a cycle ahead of `latest`, counting around the wrap (serial
/// number arithmetic, as in RFC 1982). Values that finish out of order are
/// only a few increments apart, so this is never ambiguous in practice.
pub fn is_newer(count: i64, latest: i64) -> bool {
    const CYCLE_MASK: u64 = i64::MAX as u64; // 2^63 - 1
    let ahead = (count as u64).wrapping_sub(latest as u64) & CYCLE_MASK;
    ahead != 0 && ahead < 1 << 62
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, atomic::AtomicI64};

    use super::{CounterStore, is_newer};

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

    #[tokio::test]
    async fn memory_increment_wraps_from_max_to_zero() {
        let store = CounterStore::Memory(Arc::new(AtomicI64::new(i64::MAX)));
        assert_eq!(store.increment().await.unwrap(), 0);
        assert_eq!(store.increment().await.unwrap(), 1);
        assert_eq!(store.get().await.unwrap(), 1);
    }

    #[test]
    fn is_newer_compares_nearby_values() {
        assert!(is_newer(5, 4));
        assert!(!is_newer(4, 5));
        assert!(!is_newer(4, 4));
    }

    #[test]
    fn is_newer_counts_around_the_wrap() {
        assert!(is_newer(0, i64::MAX));
        assert!(is_newer(2, i64::MAX - 2));
        assert!(!is_newer(i64::MAX, 0));
        assert!(!is_newer(i64::MAX - 2, 2));
    }
}

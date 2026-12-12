//! The `counter` table: a single row holding N.

use sqlx::PgPool;

/// The current value of N.
pub async fn get(db: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT value FROM counter WHERE id = 1")
        .fetch_one(db)
        .await
}

/// Add one to N and return the new value. Atomic: concurrent calls each get
/// a different value.
pub async fn increment(db: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("UPDATE counter SET value = value + 1 WHERE id = 1 RETURNING value")
        .fetch_one(db)
        .await
}

/// Lock the counter row until `tx` ends, so any `increment` meanwhile has to
/// wait. For tests that need an increment to be in progress.
#[cfg(test)]
pub async fn lock(tx: &mut sqlx::PgTransaction<'_>) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1 FROM counter WHERE id = 1 FOR UPDATE")
        .execute(&mut **tx)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    #[sqlx::test]
    async fn starts_at_zero(db: PgPool) {
        assert_eq!(super::get(&db).await.unwrap(), 0);
    }

    #[sqlx::test]
    async fn concurrent_increments_each_get_a_different_value(db: PgPool) {
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..50 {
            let db = db.clone();
            tasks.spawn(async move { super::increment(&db).await.unwrap() });
        }

        let mut values = tasks.join_all().await;
        values.sort();
        assert_eq!(values, (1..=50).collect::<Vec<i64>>());
        assert_eq!(super::get(&db).await.unwrap(), 50);
    }
}

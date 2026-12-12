//! The database layer. Every SQL query in the app lives in a submodule here,
//! one per table. See STYLE.md, "Database".

pub mod counter;

use sqlx::{PgPool, migrate::Migrator, postgres::PgPoolOptions};

/// The migrations in `migrations/`, embedded in the binary at compile time.
pub static MIGRATOR: Migrator = sqlx::migrate!();

/// Connect to the database at `url` and apply any pending migrations.
///
/// Fails if a migration that was already applied has since been changed: its
/// checksum no longer matches the one recorded in `_sqlx_migrations`.
pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(url)
        .await?;
    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

//! PostgreSQL adapter (SQLx): connection pool, migrations and, later, the
//! repository implementations of the domain ports.

use std::time::Duration;

use sqlx::{PgPool, migrate::MigrateError, postgres::PgPoolOptions};

/// Creates the connection pool and checks that the database answers.
///
/// `PgPool` is cheap to clone: inside it is an `Arc` (shared pointer), so every
/// clone points to the same pool. That is how it gets shared between requests.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        // How long a request waits for a free connection before failing.
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await
}

/// Applies pending migrations from `backend/migrations`.
///
/// `migrate!` embeds the SQL files into the binary at compile time, so the
/// production image does not need the `.sql` files.
pub async fn run_migrations(pool: &PgPool) -> Result<(), MigrateError> {
    sqlx::migrate!("../../migrations").run(pool).await
}

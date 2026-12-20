mod config;

use anyhow::Context;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use crate::config::Config;

// `#[tokio::main]` starts the async runtime (a thread pool for network I/O)
// and runs this function inside it.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // `.env` is only for development; in production the variables come from Docker.
    dotenvy::dotenv().ok();
    init_tracing();

    let config = Config::from_env()?;

    // Fail fast: without a database the app is useless, so better a clear error now
    // than half-working requests later.
    let pool = rehab_adapters::postgres::connect(&config.database_url)
        .await
        .context("cannot connect to the database (is `docker compose up -d` running?)")?;
    rehab_adapters::postgres::run_migrations(&pool)
        .await
        .context("cannot apply database migrations")?;
    tracing::info!("database ready");

    let listener = TcpListener::bind(config.bind_addr)
        .await
        .with_context(|| format!("cannot listen on {}", config.bind_addr))?;
    tracing::info!("listening on http://{}", config.bind_addr);

    let state = rehab_adapters::http::AppState { pool };
    rehab_adapters::http::serve(listener, state, shutdown_signal()).await?;

    tracing::info!("server stopped");
    Ok(())
}

/// Log level comes from `RUST_LOG` (e.g. `info`, `debug`, `rehab=debug,tower_http=debug`).
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

/// Resolves on Ctrl+C or SIGTERM (what `docker stop` sends), so in-flight
/// requests can finish before the process exits.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("cannot listen for Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("cannot listen for SIGTERM")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    // Wait for whichever comes first.
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}

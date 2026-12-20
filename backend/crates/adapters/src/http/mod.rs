//! HTTP adapter (Axum): routes, handlers and the request/response JSON types.

mod error;
mod health;

pub use error::ApiError;

use axum::{Router, routing::get};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;

/// Shared state handed to every handler (Axum's `State` extractor).
/// Cloning it is cheap: `PgPool` is a shared pointer to one pool.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

/// Serves the API on `listener` until `shutdown` resolves; then it stops
/// accepting connections and waits for in-flight requests to finish.
pub async fn serve(
    listener: TcpListener,
    state: AppState,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown)
        .await
}

/// Builds the whole HTTP API. Every route lives under `/api`, so the frontend
/// can proxy (or serve) it from the same origin.
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health::health))
        // Unknown `/api/...` paths answer with the same JSON error format.
        .fallback(|| async { ApiError::NotFound });

    Router::new()
        .nest("/api", api)
        // Logs one line per request (method, path, status, latency) through `tracing`.
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

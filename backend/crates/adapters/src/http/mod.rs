//! HTTP adapter (Axum): routes, handlers and the request/response JSON types.

mod health;

use axum::{Router, routing::get};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;

/// Serves the API on `listener` until `shutdown` resolves; then it stops
/// accepting connections and waits for in-flight requests to finish.
pub async fn serve(
    listener: TcpListener,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, router())
        .with_graceful_shutdown(shutdown)
        .await
}

/// Builds the whole HTTP API. Every route lives under `/api`, so the frontend
/// can proxy (or serve) it from the same origin.
pub fn router() -> Router {
    let api = Router::new().route("/health", get(health::health));

    Router::new()
        .nest("/api", api)
        // Logs one line per request (method, path, status, latency) through `tracing`.
        .layer(TraceLayer::new_for_http())
}

//! Integration tests for the HTTP adapter: the whole router, called in memory
//! (no port is opened), like `MockMvc` in Spring.

use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use rehab_adapters::http::{AppState, router};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt; // brings `oneshot`

/// Sends a GET to the router and returns the status and the JSON body.
async fn get(pool: PgPool, uri: &str) -> (StatusCode, serde_json::Value) {
    let request = Request::get(uri).body(Body::empty()).unwrap();
    let response = router(AppState { pool }).oneshot(request).await.unwrap();

    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// A pool pointing to a closed port: every query fails quickly.
fn unreachable_pool() -> PgPool {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(500))
        .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
        .unwrap()
}

// `#[sqlx::test]` creates a fresh temporary database for this test (using
// DATABASE_URL to reach the server), applies the migrations and drops it after.
#[sqlx::test(migrations = "../../migrations")]
async fn health_is_ok_with_database(pool: PgPool) {
    let (status, body) = get(pool, "/api/health").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["database"], "ok");
}

#[tokio::test]
async fn health_is_unavailable_without_database() {
    let (status, body) = get(unreachable_pool(), "/api/health").await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["database"], "unavailable");
}

#[tokio::test]
async fn unknown_api_route_returns_json_404() {
    let (status, body) = get(unreachable_pool(), "/api/does-not-exist").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "not_found");
}

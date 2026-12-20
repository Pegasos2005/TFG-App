use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
}

/// `GET /api/health`: answers while the process is up.
/// It will also check the database once there is one.
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

use axum::Router;
use axum::routing::get;
use axum::{Json};
use serde::Serialize;

use crate::clusters;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub fn main_router() -> Router {
    Router::new()
        .nest("/api/v1/clusters",clusters::cluster_router())
        .route("/healthz", get(health))
}

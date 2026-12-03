use axum::extract::Path;
use axum::{Json, extract::State};
use serde::Serialize;

use crate::helpers::map_kubernetes_error::ApiError;
use crate::helpers::map_kubernetes_error::map_kubernetes_error;
use crate::pod::domain::pod::PodSummary;
use crate::pod::presentation::AppState;

#[derive(Serialize)]
pub(in crate::pod) struct PodResponse {
    name: String,
    namespace: String,
    phase: String,
    ready_containers: usize,
    total_containers: usize,
    restarts: i32,
}

impl From<PodSummary> for PodResponse {
    fn from(pod: PodSummary) -> Self {
        Self {
            name: pod.name,
            namespace: pod.namespace,
            phase: pod.phase,
            ready_containers: pod.ready_containers,
            total_containers: pod.total_containers,
            restarts: pod.restarts,
        }
    }
}

pub(in crate::pod) async fn list_pods(
    Path((context, namespace)): Path<(String, String)>,
    State(state): State<AppState>,
) -> Result<Json<Vec<PodResponse>>, ApiError> {
    let result = state
        .pods
        .list(&context, &namespace)
        .await
        .map_err(map_kubernetes_error)?;

    let response = result.into_iter().map(PodResponse::from).collect();

    Ok(Json(response))
}

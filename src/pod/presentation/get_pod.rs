use axum::{Json, extract::Path, extract::State};
use serde::Serialize;

use crate::helpers::map_kubernetes_error::ApiError;
use crate::helpers::map_kubernetes_error::map_kubernetes_error;
use crate::pod::domain::pod_details::ContainerSummary;
use crate::pod::domain::pod_details::PodDetails;
use crate::pod::presentation::AppState;

#[derive(Serialize)]
pub(in crate::pod) struct ContainerResponse {
    name: String,
    image: String,
    ready: bool,
    restart_count: i32,
}

#[derive(Serialize)]
pub(in crate::pod) struct PodDetailsResponse {
    name: String,
    namespace: String,
    phase: String,
    node_name: Option<String>,
    pod_ip: Option<String>,
    containers: Vec<ContainerResponse>,
}

impl From<ContainerSummary> for ContainerResponse {
    fn from(container: ContainerSummary) -> Self {
        Self {
            image: container.image,
            name: container.name,
            ready: container.ready,
            restart_count: container.restart_count,
        }
    }
}

impl From<PodDetails> for PodDetailsResponse {
    fn from(pod: PodDetails) -> Self {
        let containers = pod
            .containers
            .into_iter()
            .map(|c| ContainerResponse::from(c))
            .collect();

        Self {
            name: pod.name,
            namespace: pod.namespace,
            phase: pod.phase,
            node_name: pod.node_name,
            pod_ip: pod.pod_ip,
            containers: containers,
        }
    }
}

pub(in crate::pod) async fn get_pod(
    Path((context, namespace, pod_name)): Path<(String, String, String)>,

    State(state): State<AppState>,
) -> Result<Json<PodDetailsResponse>, ApiError> {
    let pod = state
        .pods
        .get(&context, &namespace, &pod_name)
        .await
        .map_err(map_kubernetes_error)?;

    Ok(Json(PodDetailsResponse::from(pod)))
}

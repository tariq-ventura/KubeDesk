use k8s_openapi::api::core::v1::Pod;

use crate::pod::domain::pod::PodSummary;
use kube::{ResourceExt};

pub(in crate::pod::infrastructure) fn map_pod(pod: &Pod, fallback_namespace: &str) -> PodSummary {
    let name = pod.name_any();

    let namespace = pod
        .namespace()
        .unwrap_or_else(|| fallback_namespace.to_string());

    let phase = pod
        .status
        .as_ref()
        .and_then(|status| status.phase.as_deref())
        .unwrap_or("Unknown")
        .to_string();

    let ready_containers = pod
        .status
        .as_ref()
        .and_then(|status| status.container_statuses.as_ref())
        .map(|containers| containers.iter().filter(|c| c.ready).count())
        .unwrap_or(0);

    let total_containers = pod
        .spec
        .as_ref()
        .map(|spec| spec.containers.len())
        .unwrap_or(0);

    let restarts = pod
        .status
        .as_ref()
        .and_then(|status| status.container_statuses.as_ref())
        .map(|containers| containers.iter().map(|c| c.restart_count).sum())
        .unwrap_or(0);

    PodSummary {
        name,
        namespace,
        phase,
        ready_containers,
        total_containers,
        restarts,
    }
}
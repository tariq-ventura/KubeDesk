use k8s_openapi::api::core::v1::Pod;
use kube::ResourceExt;

use crate::pod::domain::pod_details::ContainerSummary;
use crate::pod::domain::pod_details::PodDetails;

pub(in crate::pod::infrastructure) fn map_pod_details(
    pod: &Pod,
    fallback_namespace: &str,
) -> PodDetails {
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

    // Conservar Option<String>.
    let node_name = pod.spec.as_ref().and_then(|spec| spec.node_name.clone());

    let pod_ip = pod.status.as_ref().and_then(|status| status.pod_ip.clone());

    // Obtener estados de contenedores, si existen.
    let statuses = pod
        .status
        .as_ref()
        .and_then(|status| status.container_statuses.as_deref())
        .unwrap_or(&[]);

    // Recorrer spec y buscar el estado por nombre.
    let containers: Vec<ContainerSummary> = pod
        .spec
        .as_ref()
        .map(|spec| {
            spec.containers
                .iter()
                .map(|container| {
                    let status = statuses.iter().find(|s| s.name == container.name);

                    ContainerSummary {
                        name: container.name.clone(),

                        image: container
                            .image
                            .clone()
                            .unwrap_or_else(|| "Unknown".to_string()),

                        ready: status.is_some_and(|s| s.ready),

                        restart_count: status.map_or(0, |s| s.restart_count),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    PodDetails {
        name,
        namespace,
        phase,
        node_name,
        pod_ip,
        containers,
    }
}

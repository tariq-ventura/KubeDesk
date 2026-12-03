use async_trait::async_trait;
use k8s_openapi::api::core::v1::Pod;
use kube::{Api, Client, api::ListParams};

use crate::helpers::create_client::create_client;
use crate::helpers::kubernetes_errors::KubernetesError;
use crate::helpers::map_kube_error::map_kube_error;
use crate::pod::application::pod::PodRepository;
use crate::pod::domain::pod::PodSummary;
use crate::pod::domain::pod_details::PodDetails;
use crate::pod::infrastructure::map_pod::map_pod;
use crate::pod::infrastructure::map_pod_details::map_pod_details;
pub(in crate::pod) struct KubernetesPodRepository;

#[async_trait]
impl PodRepository for KubernetesPodRepository {
    async fn list(
        &self,
        context: &str,
        namespace: &str,
    ) -> Result<Vec<PodSummary>, KubernetesError> {
        let client: Client = create_client(context)
            .await
            .map_err(|e| KubernetesError::Internal(e.to_string()))?;

        let pods: Api<Pod> = Api::namespaced(client, namespace);

        let result = pods
            .list(&ListParams::default())
            .await
            .map_err(map_kube_error)?;

        let summaries = result
            .items
            .iter()
            .map(|pod| map_pod(pod, namespace))
            .collect();

        Ok(summaries)
    }

    async fn get(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
    ) -> Result<PodDetails, KubernetesError> {
        let client = create_client(context)
            .await
            .map_err(|e| KubernetesError::Internal(e.to_string()))?;

        let pods: Api<Pod> = Api::namespaced(client, namespace);

        let pod = pods.get(pod_name).await.map_err(map_kube_error)?;

        Ok(map_pod_details(&pod, namespace))
    }
}

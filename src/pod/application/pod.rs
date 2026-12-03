use async_trait::async_trait;
use std::sync::Arc;

use crate::helpers::kubernetes_errors::KubernetesError;
use crate::pod::domain::pod::PodSummary;
use crate::pod::domain::pod_details::PodDetails;

#[async_trait]
pub(in crate::pod) trait PodRepository: Send + Sync {
    async fn list(
        &self,
        context: &str,
        namespace: &str,
    ) -> Result<Vec<PodSummary>, KubernetesError>;

    async fn get(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
    ) -> Result<PodDetails, KubernetesError>;
}

#[derive(Clone)]
pub(in crate::pod) struct PodService {
    repository: Arc<dyn PodRepository>,
}

impl PodService {
    pub(in crate::pod) fn new(repository: Arc<dyn PodRepository>) -> Self {
        Self { repository }
    }

    pub(in crate::pod) async fn list(
        &self,
        context: &str,
        namespace: &str,
    ) -> Result<Vec<PodSummary>, KubernetesError> {
        self.repository.list(context, namespace).await
    }

    pub(in crate::pod) async fn get(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
    ) -> Result<PodDetails, KubernetesError> {
        self.repository.get(context, namespace, pod_name).await
    }
}

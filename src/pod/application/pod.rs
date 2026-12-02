use std::sync::Arc;
use async_trait::async_trait;

use crate::helpers::kubernetes_errors::KubernetesError;
use crate::pod::domain::pod::PodSummary;
use crate::pod::domain::pod_details::PodDetails;

#[async_trait]
pub trait PodRepository: Send + Sync {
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
pub struct PodService {
    repository: Arc<dyn PodRepository>,
}

impl PodService {
    pub fn new(repository: Arc<dyn PodRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(
        &self,
        context: &str,
        namespace: &str,
    ) -> Result<Vec<PodSummary>, KubernetesError> {
        self.repository.list(context, namespace).await
    }

    pub async fn get(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
    ) -> Result<PodDetails, KubernetesError> {
        self.repository.get(context, namespace, pod_name).await
    }
}

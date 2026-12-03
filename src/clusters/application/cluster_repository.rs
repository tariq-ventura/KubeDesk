use async_trait::async_trait;
use std::sync::Arc;

use crate::{
    clusters::domain::cluster_context::ClusterContext, helpers::kubernetes_errors::KubernetesError,
};

#[async_trait]
pub(in crate::clusters) trait ContextRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<ClusterContext>, KubernetesError>;
}

#[derive(Clone)]
pub(in crate::clusters) struct ContextService {
    repository: Arc<dyn ContextRepository>,
}

impl ContextService {
    pub fn new(repository: Arc<dyn ContextRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<ClusterContext>, KubernetesError> {
        self.repository.list().await
    }

    pub async fn get(&self, name: &str) -> Result<Option<ClusterContext>, KubernetesError> {
        let contexts = self.repository.list().await?;
        Ok(contexts.into_iter().find(|c| c.name == name))
    }
}

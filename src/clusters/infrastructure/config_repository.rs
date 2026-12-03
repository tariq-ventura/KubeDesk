use async_trait::async_trait;
use kube::config::Kubeconfig;

use crate::clusters::application::cluster_repository::ContextRepository;
use crate::clusters::domain::cluster_context::ClusterContext;
use crate::helpers::kubernetes_errors::KubernetesError;

pub(in crate::clusters) struct KubeconfigRepository;

#[async_trait]
impl ContextRepository for KubeconfigRepository {
    async fn list(&self) -> Result<Vec<ClusterContext>, KubernetesError> {
        let config =
            Kubeconfig::read().map_err(|error| KubernetesError::Internal(error.to_string()))?;

        let current = config.current_context.clone();

        let mut contexts: Vec<ClusterContext> = config
            .contexts
            .iter()
            .filter_map(|item| {
                let details = item.context.as_ref()?;

                Some(ClusterContext {
                    name: item.name.clone(),
                    cluster: details.cluster.clone(),
                    namespace: details
                        .namespace
                        .clone()
                        .unwrap_or_else(|| "default".to_string()),
                    is_current: current.as_deref() == Some(item.name.as_str()),
                })
            })
            .collect();

        contexts.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(contexts)
    }
}

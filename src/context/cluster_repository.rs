use std::sync::Arc;

use crate::context::cluster_context::ClusterContext;

pub trait ContextRepository: Send + Sync {
    fn list(&self) -> Result<Vec<ClusterContext>, String>;
}

#[derive(Clone)]
pub struct ContextService {
    repository: Arc<dyn ContextRepository>,
}

impl ContextService {
    pub fn new(repository: Arc<dyn ContextRepository>) -> Self {
        Self { repository }
    }

    pub fn list(&self) -> Result<Vec<ClusterContext>, String> {
        self.repository.list()
    }

    pub fn get(&self, name: &str) -> Result<Option<ClusterContext>, String> {
        let contexts = self.repository.list()?;
        Ok(contexts.into_iter().find(|c| c.name == name))
    }
}
pub(in crate::clusters) mod application;
pub(in crate::clusters) mod domain;
pub(in crate::clusters) mod infrastructure;
pub(in crate::clusters) mod presentation;
mod tests;

use std::sync::Arc;
use axum::{Router};

use crate::clusters::application::cluster_repository::ContextService;
use crate::clusters::infrastructure::config_repository::KubeconfigRepository;
use crate::clusters::presentation::contexts_router;

pub fn cluster_router() -> Router {
    let config_repo = Arc::new(KubeconfigRepository);
    let context_service = ContextService::new(config_repo);

    Router::new()
        .merge(contexts_router(context_service))
}
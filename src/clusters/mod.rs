pub(crate) mod application;
pub(crate) mod domain;
pub(crate) mod infrastructure;
pub(crate) mod presentation;
mod tests;

use std::sync::Arc;
use axum::{Router, routing::get};

use crate::clusters::application::cluster_repository::ContextService;
use crate::clusters::infrastructure::config_repository::KubeconfigRepository;
use crate::clusters::presentation::contexts_router;

pub fn cluster_router() -> Router {
    let config_repo = Arc::new(KubeconfigRepository);
    let context_service = ContextService::new(config_repo);

    Router::new()
        .nest("/contexts", contexts_router(context_service))
}
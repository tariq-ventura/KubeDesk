pub(in crate::clusters) mod get_context;
pub(in crate::clusters) mod list_contexts;

use axum::{Router, routing::get};

use crate::clusters::application::cluster_repository::ContextService;
use crate::clusters::domain::cluster_context::ClusterContext;
use crate::clusters::presentation::get_context::get_context;
use crate::clusters::presentation::list_contexts::list_contexts;
use serde::Serialize;

#[derive(Serialize)]
pub(in crate::clusters) struct ContextResponse {
    name: String,
    cluster: String,
    namespace: String,
    is_current: bool,
}

#[derive(Clone)]
pub(in crate::clusters) struct AppState {
    contexts: ContextService,
}

impl From<ClusterContext> for ContextResponse {
    fn from(context: ClusterContext) -> Self {
        Self {
            name: context.name,
            cluster: context.cluster,
            namespace: context.namespace,
            is_current: context.is_current,
        }
    }
}

pub(in crate::clusters) fn contexts_router(context_service: ContextService) -> Router {
    Router::new()
        .route("/", get(list_contexts))
        .route("/{name}", get(get_context))
        .with_state(AppState {
            contexts: context_service,
        })
}

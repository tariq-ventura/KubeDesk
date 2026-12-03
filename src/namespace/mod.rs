pub(in crate::namespace) mod domain;
pub(in crate::namespace) mod application;
pub(in crate::namespace) mod infrastructure;
pub(in crate::namespace) mod presentation;

use axum::Router;
use std::sync::Arc;

use crate::namespace::{application::namespace::NamespaceService, infrastructure::namespace::KubernetesNamespaceRepository};
use crate::namespace::presentation::namespace_router;

pub fn namespaces_router() -> Router {
    let namespace_service = NamespaceService::new(Arc::new(KubernetesNamespaceRepository));

    Router::new().merge(namespace_router(namespace_service))
}
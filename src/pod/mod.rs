pub(in crate::pod) mod application;
pub(in crate::pod) mod domain;
pub(in crate::pod) mod infrastructure;
pub(in crate::pod) mod presentation;
mod tests;

use std::sync::Arc;
use axum::{Router};

use crate::pod::application::pod::PodService;
use crate::pod::infrastructure::pod::KubernetesPodRepository;
use crate::pod::presentation::pod_router;

pub fn pods_router() -> Router {
    let pod_service = PodService::new(Arc::new(KubernetesPodRepository));

    Router::new()
        .merge(pod_router(pod_service))
}
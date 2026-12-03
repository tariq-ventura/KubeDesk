pub (in crate::pod) mod list_pods;
pub (in crate::pod) mod get_pod;

use axum::{Router, routing::get};

use crate::pod::application::pod::PodService;
use crate::pod::presentation::list_pods::list_pods;
use crate::pod::presentation::get_pod::get_pod;

#[derive(Clone)]
pub(in crate::pod) struct AppState {
    pods: PodService
}

pub(in crate::pod) fn pod_router(pod_service: PodService) -> Router {
    Router::new()
        .route("/", get(list_pods))
        .route("/{pod_name}", get(get_pod))
        .with_state(AppState { 
            pods: pod_service 
        })
}
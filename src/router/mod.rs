use axum::Router;

use crate::clusters;

pub fn main_router() -> Router {
    Router::new().nest(
        "/api/v1/clusters",
        clusters::cluster_router(),
    )
}

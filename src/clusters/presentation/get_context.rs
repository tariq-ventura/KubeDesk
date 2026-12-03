use axum::extract::Path;
use axum::{Json, extract::State};

use crate::clusters::presentation::AppState;
use crate::clusters::presentation::ContextResponse;
use crate::helpers::kubernetes_errors::KubernetesError;
use crate::helpers::map_kubernetes_error::{ApiError, map_kubernetes_error};

pub(in crate::clusters) async fn get_context(
    Path(name): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ContextResponse>, ApiError> {
    let result = state
        .contexts
        .get(&name)
        .await
        .map_err(map_kubernetes_error)?;

    match result {
        Some(context) => Ok(Json(ContextResponse::from(context))),

        None => Err(map_kubernetes_error(KubernetesError::ContextNotFound(name))),
    }
}

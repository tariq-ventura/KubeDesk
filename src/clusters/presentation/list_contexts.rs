use axum::{Json, extract::State};

use crate::clusters::presentation::AppState;
use crate::clusters::presentation::ContextResponse;
use crate::helpers::map_kubernetes_error::{ApiError, map_kubernetes_error};

pub(in crate::clusters) async fn list_contexts(
    State(state): State<AppState>,
) -> Result<Json<Vec<ContextResponse>>, ApiError> {
    let result = state.contexts.list().await.map_err(map_kubernetes_error)?;

    let response = result.into_iter().map(ContextResponse::from).collect();

    Ok(Json(response))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use axum::body::Body;
    use axum::extract::Request;
    use axum::http::StatusCode;
    use axum::{Router};
    use tower::ServiceExt;

    use crate::clusters::application::cluster_repository::{ContextRepository, ContextService};
    use crate::clusters::domain::cluster_context::ClusterContext;
    use crate::helpers::kubernetes_errors::KubernetesError;
    use crate::clusters::presentation::contexts_router;

    struct FakeContextRepository;

    #[async_trait]
    impl ContextRepository for FakeContextRepository {
        async fn list(&self) -> Result<Vec<ClusterContext>, KubernetesError> {
            let contexts: Vec<ClusterContext> = vec![
                ClusterContext{
                    name: "context-01".to_string(),
                    cluster: "context-01".to_string(),
                    is_current: true,
                    namespace: "default".to_string()
                }
            ];
            
            Ok(contexts)
        }
    }

    fn test_router() -> Router {
        contexts_router(
            ContextService::new(Arc::new(FakeContextRepository))
        )
    }

    #[tokio::test]
    async fn http_list_contexts_success() {
        let app = test_router();

        let request = Request::builder()
            .uri("/")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let contexts: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(contexts.as_array().unwrap().len(), 1);
        assert_eq!(contexts[0]["name"], "context-01");
        assert_eq!(contexts[0]["cluster"], "context-01");
        assert_eq!(contexts[0]["is_current"], true);
        assert_eq!(contexts[0]["namespace"], "default");
    }
}
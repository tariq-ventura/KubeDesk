#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use std::sync::Arc;

    use crate::clusters::application::cluster_repository::ContextRepository;
    use crate::clusters::application::cluster_repository::ContextService;
    use crate::clusters::domain::cluster_context::ClusterContext;
    use crate::helpers::kubernetes_errors::KubernetesError;

    struct FakeContextRepository;

    #[async_trait]
    impl ContextRepository for FakeContextRepository {
        async fn list(&self) -> Result<Vec<ClusterContext>, KubernetesError> {
            let mut context: Vec<ClusterContext> = vec![
                ClusterContext {
                    name: String::from("cluster-1"),
                    cluster: String::from("cluster-1"),
                    namespace: String::from("default"),
                    is_current: true,     
                }, 
                ClusterContext {
                    name: String::from("cluster-2"),
                    cluster: String::from("cluster-2"),
                    namespace: String::from("default"),
                    is_current: false,
                }
            ];

            context.sort_by(|a, b| a.name.cmp(&b.name));
            Ok(context)
        }
    }

    struct FakeErrorRepository;

    #[async_trait]
    impl ContextRepository for FakeErrorRepository {
        async fn list(&self) -> Result<Vec<ClusterContext>, KubernetesError> {
            Err(KubernetesError::Internal("error simulado".to_string()))
        }
    }

    #[tokio::test]
    async fn list_contexts() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let contexts = service.list().await.expect("Se esperaba obtener contextos");

        assert_eq!(contexts.len(), 2);
    }

    #[tokio::test]
    async fn current_context() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let contexts = service.list().await.expect("Se esperaba obtener contextos");

        let current: Vec<&ClusterContext> = contexts
            .iter()
            .filter(|context| context.is_current)
            .collect();

        assert_eq!(current.len(), 1);
        assert_eq!(current[0].name, "cluster-1");
    }

    #[tokio::test]
    async fn repository_error() {
        let repository = Arc::new(FakeErrorRepository);
        let service = ContextService::new(repository);

        let contexts = service.list().await.expect_err("error simulado");

        assert_eq!(
            contexts,
            KubernetesError::Internal("error simulado".to_string())
        );
    }

    #[tokio::test]
    async fn get_existing_context() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let context = service
            .get("cluster-1")
            .await
            .expect("Error consultando repositorio")
            .expect("El contexto debería existir");

        assert_eq!(context.name, "cluster-1");
        assert!(context.is_current);
    }

    #[tokio::test]
    async fn get_missing_context() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let context = service
            .get("cluster-3")
            .await
            .expect("no se esperaba un contexto");
        assert!(!context.is_some());
    }

    #[tokio::test]
    async fn get_context_repository_error() {
        let repository = Arc::new(FakeErrorRepository);
        let service = ContextService::new(repository);

        let contexts = service.get("cluster-1").await.expect_err("error simulado");

        assert_eq!(
            contexts,
            KubernetesError::Internal("error simulado".to_string())
        );
    }
}

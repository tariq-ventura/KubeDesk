#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use crate::context::cluster_context::ClusterContext;
    use crate::context::cluster_repository::ContextRepository;
    use crate::context::cluster_repository::ContextService;

    struct FakeContextRepository;

    impl ContextRepository for FakeContextRepository {
        fn list(&self) -> Result<Vec<ClusterContext>, String> {
            let mut context: Vec<ClusterContext> = vec![];

            context.push(ClusterContext {
                name: String::from("cluster-1"),
                cluster: String::from("cluster-1"),
                namespace: String::from("default"),
                is_current: true,
            });

            context.push(ClusterContext {
                name: String::from("cluster-2"),
                cluster: String::from("cluster-2"),
                namespace: String::from("default"),
                is_current: false,
            });

            context.sort_by(|a, b| a.name.cmp(&b.name));
            Ok(context)
        }
    }

    struct FakeErrorRepository;

    impl ContextRepository for FakeErrorRepository {
        fn list(&self) -> Result<Vec<ClusterContext>, String> {
            Err("error simulado".to_string())
        }
    }

    #[test]
    fn list_contexts() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let contexts = service.list().expect("Se esperaba obtener contextos");

        assert_eq!(contexts.len(), 2);
    }

    #[test]
    fn current_context() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let contexts = service.list().expect("Se esperaba obtener contextos");

        let current: Vec<&ClusterContext> = contexts
            .iter()
            .filter(|context| context.is_current)
            .collect();

        assert_eq!(current.len(), 1);
        assert_eq!(current[0].name, "cluster-1");
    }

    #[test]
    fn repository_error() {
        let repository = Arc::new(FakeErrorRepository);
        let service = ContextService::new(repository);

        let contexts = service.list().expect_err("error simulado");

        assert_eq!(contexts, "error simulado");
    }

    #[test]
    fn get_existing_context() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let context = service
            .get("cluster-1")
            .expect("Error consultando repositorio")
            .expect("El contexto debería existir");

        assert_eq!(context.name, "cluster-1");
        assert!(context.is_current);
    }

    #[test]
    fn get_missing_context() {
        let repository = Arc::new(FakeContextRepository);
        let service = ContextService::new(repository);

        let context = service
            .get("cluster-3")
            .expect("no se esperaba un contexto");
        assert_eq!(context.is_some(), false);
    }

    #[test]
    fn get_context_repository_error() {
        let repository = Arc::new(FakeErrorRepository);
        let service = ContextService::new(repository);

        let contexts = service.get("cluster-1").expect_err("error simulado");

        assert_eq!(contexts, "error simulado");
    }
}
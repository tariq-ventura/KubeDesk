#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClusterContext {
    pub name: String,
    pub cluster: String,
    pub namespace: String,
    pub is_current: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::clusters) struct ClusterContext {
    pub name: String,
    pub cluster: String,
    pub namespace: String,
    pub is_current: bool,
}

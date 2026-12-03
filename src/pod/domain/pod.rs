#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pod) struct PodSummary {
    pub name: String,
    pub namespace: String,
    pub phase: String,
    pub ready_containers: usize,
    pub total_containers: usize,
    pub restarts: i32,
}

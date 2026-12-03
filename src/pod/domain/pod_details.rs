#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pod) struct ContainerSummary {
    pub name: String,
    pub image: String,
    pub ready: bool,
    pub restart_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pod) struct PodDetails {
    pub name: String,
    pub namespace: String,
    pub phase: String,
    pub node_name: Option<String>,
    pub pod_ip: Option<String>,
    pub containers: Vec<ContainerSummary>,
}

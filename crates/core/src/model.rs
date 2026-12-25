//! What the user interface receives. Every field here is shown to the user or needed to draw it.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Containers,
    Editors,
    Node,
    Databases,
    Tools,
    Other,
}

/// All CPU values are a share of the whole computer: 100 means every logical CPU is busy.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemUsage {
    pub cpu_percent: f32,
    pub logical_cpus: usize,
    pub memory_used: u64,
    pub memory_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub pid: u32,
    /// The name of the program file, without its folder.
    pub name: String,
    /// A recognised tool that an interpreter runs, such as "vite".
    pub tool: Option<&'static str>,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub in_container: bool,
    /// The system did not allow reading the details of this process.
    pub limited: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Workload {
    /// Stays the same between samples, for history and selection.
    pub id: String,
    pub category: Category,
    pub name: String,
    pub project: Option<String>,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub process_count: usize,
    /// Sorted by memory. For "other" only the largest ones.
    pub processes: Vec<ProcessInfo>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: String,
    pub usage_percent: Option<f32>,
    pub memory_used: Option<u64>,
    pub memory_total: Option<u64>,
}

/// GPU metrics are optional: many systems and drivers do not offer them.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum GpuStatus {
    Available { devices: Vec<GpuInfo> },
    Unavailable { reason: String },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// Milliseconds since 1970.
    pub time: u64,
    pub system: SystemUsage,
    pub workloads: Vec<Workload>,
    pub gpu: GpuStatus,
    /// How many processes did not reveal their details.
    pub limited_processes: usize,
    /// How long it took to collect this sample.
    pub sampling_millis: f32,
}

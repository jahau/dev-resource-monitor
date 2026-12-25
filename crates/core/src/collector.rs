//! Reads the state of the computer through `sysinfo`. It needs no administrator rights: details that the
//! system does not reveal are left out and counted.

use std::collections::HashMap;
use std::path::PathBuf;

use sysinfo::{Gpus, MemoryRefreshKind, Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::classify::tool_from_args;
use crate::model::{GpuInfo, GpuStatus, SystemUsage};
use crate::project;

/// A process as the rest of the crate sees it. There is deliberately no field for a command line, an
/// environment or a path.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawProcess {
    pub pid: u32,
    pub parent: Option<u32>,
    pub start_time: u64,
    pub name: String,
    pub tool: Option<&'static str>,
    pub project: Option<String>,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub limited: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RawSample {
    pub system: SystemUsage,
    pub processes: Vec<RawProcess>,
    pub gpu: GpuStatus,
}

/// Where samples come from. Tests use made-up sources. A source stays on the thread that created it.
pub trait Source {
    fn sample(&mut self) -> Result<RawSample, String>;
}

#[derive(Clone, Default)]
struct Details {
    tool: Option<&'static str>,
    project: Option<String>,
}

pub struct SystemSource {
    system: System,
    /// None until the second sample: finding graphics processors can take more than a second.
    gpus: Option<Result<Gpus, String>>,
    samples: u32,
    home: Option<PathBuf>,
    /// What was found out about a process when it was first seen. The name is part of the key because a
    /// process can replace its program.
    details: HashMap<(u32, u64, String), Details>,
}

impl SystemSource {
    /// Takes a first reading. CPU use is measured between two readings, so the first sample after this
    /// covers the time in between.
    pub fn new() -> Result<Self, String> {
        let system = System::new().map_err(|e| format!("The system information cannot be read: {e}"))?;
        let mut source = Self { system, gpus: None, samples: 0, home: std::env::home_dir(), details: HashMap::new() };
        source.refresh();
        Ok(source)
    }

    fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory_specifics(MemoryRefreshKind::everything());
        // Environment variables, users, disk use and threads are not requested.
        let kind = ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_exe(UpdateKind::OnlyIfNotSet)
            .with_cmd(UpdateKind::OnlyIfNotSet)
            .with_cwd(UpdateKind::OnlyIfNotSet)
            .without_tasks();
        self.system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
    }

    fn read_processes(&mut self, cpus: f32) -> Vec<RawProcess> {
        let mut seen = HashMap::with_capacity(self.details.len());
        let mut processes = Vec::with_capacity(self.system.processes().len());
        for (pid, process) in self.system.processes() {
            if process.thread_kind().is_some() || is_kernel_thread(process) {
                continue;
            }
            let name = display_name(process);
            let key = (pid.as_u32(), process.start_time(), name.clone());
            let details = self.details.remove(&key).unwrap_or_else(|| Details {
                tool: tool_from_args(process.cmd().iter().filter_map(|a| a.to_str())),
                project: process.cwd().and_then(|d| project::find(d, self.home.as_deref())),
            });
            processes.push(RawProcess {
                pid: pid.as_u32(),
                parent: process.parent().map(|p| p.as_u32()),
                start_time: process.start_time(),
                name,
                tool: details.tool,
                project: details.project.clone(),
                cpu_percent: finite(process.cpu_usage() / cpus),
                memory_bytes: process.memory(),
                limited: process.exe().is_none(),
            });
            seen.insert(key, details);
        }
        self.details = seen;
        processes
    }

    fn read_gpus(&mut self) -> GpuStatus {
        if self.samples < 2 {
            return GpuStatus::Unavailable { reason: "Not read yet.".to_owned() };
        }
        match &mut self.gpus {
            Some(Ok(gpus)) => gpus.refresh(true),
            Some(Err(_)) => {}
            None => self.gpus = Some(Gpus::new_with_refreshed_list().map_err(|e| e.to_string())),
        }
        match &self.gpus {
            Some(Ok(gpus)) => describe_gpus(gpus.iter().map(|g| GpuInfo {
                name: g.model().or(g.vendor()).unwrap_or("Graphics processor").to_owned(),
                usage_percent: g.usage().map(finite),
                // On Windows this would be the memory of this application only (DXGI QueryVideoMemoryInfo).
                memory_used: if cfg!(windows) { None } else { g.used_memory() },
                memory_total: g.total_memory(),
            })),
            _ => GpuStatus::Unavailable { reason: "The graphics driver does not offer readings.".to_owned() },
        }
    }
}

impl Source for SystemSource {
    fn sample(&mut self) -> Result<RawSample, String> {
        self.refresh();
        self.samples = self.samples.saturating_add(1);
        let logical_cpus = self.system.cpus().len().max(1);
        let memory_total = self.system.total_memory();
        if memory_total == 0 {
            return Err("The system does not reveal its memory use.".to_owned());
        }
        Ok(RawSample {
            system: SystemUsage {
                cpu_percent: finite(self.system.global_cpu_usage()),
                logical_cpus,
                memory_used: self.system.used_memory(),
                memory_total,
                swap_used: self.system.used_swap(),
                swap_total: self.system.total_swap(),
            },
            processes: self.read_processes(logical_cpus as f32),
            gpu: self.read_gpus(),
        })
    }
}

/// A device without any reading is as good as none.
fn describe_gpus(devices: impl Iterator<Item = GpuInfo>) -> GpuStatus {
    let (devices, silent): (Vec<_>, Vec<_>) = devices.partition(|d| d.usage_percent.is_some() || d.memory_used.is_some());
    match (devices.is_empty(), silent.first()) {
        (false, _) => GpuStatus::Available { devices },
        (true, Some(device)) => GpuStatus::Unavailable { reason: format!("{} does not offer readings.", device.name) },
        (true, None) => GpuStatus::Unavailable { reason: "No graphics processor with readings was found.".to_owned() },
    }
}

fn finite(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0.0, 100.0) } else { 0.0 }
}

/// The file name of the program. The name that the system reports can be cut off or changed by the process.
fn display_name(process: &Process) -> String {
    process
        .exe()
        .and_then(|p| p.file_name())
        .filter(|n| !n.is_empty())
        .unwrap_or(process.name())
        .to_string_lossy()
        .trim_end_matches(" (deleted)")
        .to_owned()
}

/// Linux lists its own threads as processes below number 2.
fn is_kernel_thread(process: &Process) -> bool {
    cfg!(target_os = "linux")
        && process.exe().is_none()
        && (process.pid().as_u32() == 2 || process.parent().is_some_and(|p| p.as_u32() == 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(usage: Option<f32>) -> GpuInfo {
        GpuInfo { name: "Card".to_owned(), usage_percent: usage, memory_used: None, memory_total: None }
    }

    #[test]
    fn gpus_without_readings_are_reported_as_unavailable() {
        let reason = |status| match status {
            GpuStatus::Unavailable { reason } => reason,
            GpuStatus::Available { .. } => panic!("should be unavailable"),
        };
        assert!(reason(describe_gpus(std::iter::empty())).contains("No graphics processor"));
        assert_eq!(reason(describe_gpus([gpu(None)].into_iter())), "Card does not offer readings.");
        let mixed = describe_gpus([gpu(None), gpu(Some(3.0))].into_iter());
        assert_eq!(mixed, GpuStatus::Available { devices: vec![gpu(Some(3.0))] });
    }

    #[test]
    fn odd_readings_are_contained() {
        assert_eq!([finite(f32::NAN), finite(-1.0), finite(250.0), finite(12.5)], [0.0, 0.0, 100.0, 12.5]);
    }
}

//! Alerts for values that stay high. Everything is evaluated and kept on this computer.

use std::collections::{HashMap, VecDeque};

use serde::Serialize;

use crate::model::{Category, Snapshot};
use crate::settings::{AlertSettings, Limit};

const MAX_ALERTS: usize = 100;
const GIGABYTE: f32 = 1024.0 * 1024.0 * 1024.0;

/// An alert ends only when the value falls clearly below the limit, so that it does not flicker.
const END_SHARE: f32 = 0.9;

/// After a longer pause, such as standby, waiting times start over.
const MAX_GAP: u64 = 90_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AlertKind {
    SystemCpu,
    SystemMemory,
    WorkloadCpu,
    WorkloadMemory,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub id: u64,
    pub kind: AlertKind,
    /// The workload, or none for the whole computer.
    pub workload: Option<String>,
    pub started: u64,
    /// None while the value is still high.
    pub ended: Option<u64>,
    /// The highest value so far, in the unit of the limit.
    pub peak: f32,
    pub limit: f32,
}

impl Alert {
    /// One sentence for a notification.
    pub fn text(&self) -> String {
        let subject = self.workload.as_deref().unwrap_or("The computer");
        match self.kind {
            AlertKind::SystemCpu | AlertKind::WorkloadCpu => format!("{subject} uses {:.0} % of the CPU.", self.peak),
            AlertKind::SystemMemory => format!("{subject} uses {:.0} % of its memory.", self.peak),
            AlertKind::WorkloadMemory => format!("{subject} uses {:.1} GB of memory.", self.peak),
        }
    }
}

type Key = (AlertKind, Option<String>);

#[derive(Debug, Default)]
pub struct Alerts {
    /// Since when a value has been at or above its limit.
    high_since: HashMap<Key, u64>,
    active: HashMap<Key, u64>,
    log: VecDeque<Alert>,
    next_id: u64,
    last_time: u64,
}

impl Alerts {
    /// Looks at a new sample and returns alerts that start with it.
    pub fn update(&mut self, snapshot: &Snapshot, settings: &AlertSettings) -> Vec<Alert> {
        let now = snapshot.time;
        if now < self.last_time || now - self.last_time > MAX_GAP {
            self.high_since.clear();
        }
        self.last_time = now;

        let system = &snapshot.system;
        let memory_percent =
            if system.memory_total == 0 { 0.0 } else { system.memory_used as f32 / system.memory_total as f32 * 100.0 };
        let mut values = vec![
            ((AlertKind::SystemCpu, None), settings.system_cpu, system.cpu_percent),
            ((AlertKind::SystemMemory, None), settings.system_memory, memory_percent),
        ];
        for workload in snapshot.workloads.iter().filter(|w| w.category != Category::Other) {
            let name = Some(match &workload.project {
                Some(project) => format!("{} ({project})", workload.name),
                None => workload.name.clone(),
            });
            values.push(((AlertKind::WorkloadCpu, name.clone()), settings.workload_cpu, workload.cpu_percent));
            values.push(((AlertKind::WorkloadMemory, name), settings.workload_memory, workload.memory_bytes as f32 / GIGABYTE));
        }

        // Workloads that have ended and limits that were switched off no longer count as high.
        let watched: HashMap<&Key, ()> = values.iter().filter(|(_, limit, _)| limit.enabled).map(|(key, ..)| (key, ())).collect();
        self.high_since.retain(|key, _| watched.contains_key(key));
        let ended: Vec<Key> = self.active.keys().filter(|key| !watched.contains_key(key)).cloned().collect();
        for key in ended {
            self.end(&key, now);
        }

        values
            .into_iter()
            .filter(|(_, limit, _)| limit.enabled)
            .filter_map(|(key, limit, value)| self.check(key, limit, value, now))
            .collect()
    }

    /// The newest first.
    pub fn log(&self) -> Vec<Alert> {
        self.log.iter().rev().cloned().collect()
    }

    /// Removes alerts that have ended.
    pub fn clear_ended(&mut self) {
        self.log.retain(|a| a.ended.is_none());
    }

    fn check(&mut self, key: Key, limit: Limit, value: f32, now: u64) -> Option<Alert> {
        if let Some(id) = self.active.get(&key).copied() {
            if value < limit.value * END_SHARE {
                self.end(&key, now);
            } else if let Some(alert) = self.log.iter_mut().find(|a| a.id == id) {
                alert.peak = alert.peak.max(value);
            }
            return None;
        }
        if value < limit.value {
            self.high_since.remove(&key);
            return None;
        }
        let since = *self.high_since.entry(key.clone()).or_insert(now);
        if now - since < u64::from(limit.seconds) * 1000 {
            return None;
        }
        self.high_since.remove(&key);
        self.next_id += 1;
        let alert = Alert {
            id: self.next_id,
            kind: key.0,
            workload: key.1.clone(),
            started: now,
            ended: None,
            peak: value,
            limit: limit.value,
        };
        self.active.insert(key, alert.id);
        self.log.push_back(alert.clone());
        if self.log.len() > MAX_ALERTS {
            self.log.pop_front();
        }
        Some(alert)
    }

    fn end(&mut self, key: &Key, now: u64) {
        if let Some(id) = self.active.remove(key)
            && let Some(alert) = self.log.iter_mut().find(|a| a.id == id)
        {
            alert.ended = Some(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{GpuStatus, SystemUsage, Workload};
    use crate::settings::Settings;

    fn snapshot(seconds: u64, cpu: f32, memory: f32, workload_gb: Option<f32>) -> Snapshot {
        Snapshot {
            time: 1_000_000 + seconds * 1000,
            system: SystemUsage {
                cpu_percent: cpu,
                memory_used: (memory * 100.0) as u64,
                memory_total: 10_000,
                ..SystemUsage::default()
            },
            workloads: workload_gb
                .map(|gb| Workload {
                    id: "Node.js/shop".to_owned(),
                    category: Category::Node,
                    name: "Node.js".to_owned(),
                    project: Some("shop".to_owned()),
                    cpu_percent: 0.0,
                    memory_bytes: (gb * GIGABYTE) as u64,
                    process_count: 1,
                    processes: Vec::new(),
                })
                .into_iter()
                .collect(),
            gpu: GpuStatus::Unavailable { reason: String::new() },
            limited_processes: 0,
            sampling_millis: 0.0,
        }
    }

    fn run(alerts: &mut Alerts, samples: impl IntoIterator<Item = Snapshot>) -> Vec<Alert> {
        let settings = Settings::default().alerts;
        samples.into_iter().flat_map(|s| alerts.update(&s, &settings)).collect()
    }

    #[test]
    fn only_lasting_values_raise_one_alert() {
        let mut alerts = Alerts::default();
        assert!(run(&mut alerts, (0..58).step_by(2).map(|s| snapshot(s, 95.0, 10.0, None))).is_empty());
        assert!(run(&mut alerts, [snapshot(58, 20.0, 10.0, None)]).is_empty());
        let raised = run(&mut alerts, (60..200).step_by(2).map(|s| snapshot(s, 95.0 + (s % 4) as f32, 10.0, None)));
        assert_eq!(raised.len(), 1);
        assert_eq!((raised[0].kind, raised[0].started), (AlertKind::SystemCpu, 1_120_000));
        assert_eq!(alerts.log()[0].peak, 97.0);

        // 85 is below the limit of 90 but too close to end the alert.
        run(&mut alerts, [snapshot(200, 85.0, 10.0, None)]);
        assert_eq!(alerts.log()[0].ended, None);
        run(&mut alerts, [snapshot(202, 50.0, 10.0, None)]);
        assert_eq!(alerts.log()[0].ended, Some(1_202_000));
        alerts.clear_ended();
        assert!(alerts.log().is_empty());
    }

    #[test]
    fn a_workload_alert_ends_with_the_workload() {
        let mut alerts = Alerts::default();
        let raised = run(&mut alerts, (0..=60).step_by(5).map(|s| snapshot(s, 1.0, 10.0, Some(6.0))));
        assert_eq!(raised.len(), 1);
        assert_eq!(raised[0].text(), "Node.js (shop) uses 6.0 GB of memory.");
        run(&mut alerts, [snapshot(65, 1.0, 10.0, None)]);
        assert!(alerts.log()[0].ended.is_some());
    }

    #[test]
    fn standby_does_not_count_as_waiting_time() {
        let mut alerts = Alerts::default();
        assert!(run(&mut alerts, [snapshot(0, 95.0, 10.0, None), snapshot(3600, 95.0, 10.0, None)]).is_empty());
    }

    #[test]
    fn switched_off_limits_are_ignored() {
        let mut alerts = Alerts::default();
        let mut settings = Settings::default().alerts;
        settings.system_memory = Limit { enabled: true, value: 50.0, seconds: 0 };
        assert_eq!(alerts.update(&snapshot(0, 1.0, 60.0, None), &settings).len(), 1);
        settings.system_memory.enabled = false;
        assert!(alerts.update(&snapshot(2, 1.0, 60.0, None), &settings).is_empty());
        assert!(alerts.log()[0].ended.is_some());
    }

    #[test]
    fn the_log_is_bounded() {
        let mut alerts = Alerts::default();
        let mut settings = Settings::default().alerts;
        settings.system_cpu.seconds = 0;
        for i in 0..500 {
            alerts.update(&snapshot(i, if i % 2 == 0 { 99.0 } else { 0.0 }, 1.0, None), &settings);
        }
        assert_eq!(alerts.log().len(), MAX_ALERTS);
    }
}

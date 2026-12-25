//! Ties the parts together: a reading is taken from a source, then recorded and checked against the limits.

use std::time::Instant;

use crate::alerts::{Alert, Alerts};
use crate::classify::group;
use crate::collector::{RawSample, Source};
use crate::history::{History, Point, Range};
use crate::model::{Snapshot, Workload};
use crate::settings::AlertSettings;

/// A sample with its processes grouped. Taking it is the slow part and needs no access to [`Monitor`].
pub struct Reading {
    raw: RawSample,
    workloads: Vec<Workload>,
    millis: f32,
}

impl Reading {
    pub fn take(source: &mut dyn Source) -> Result<Self, String> {
        let started = Instant::now();
        let raw = source.sample()?;
        let workloads = group(&raw.processes);
        Ok(Self { raw, workloads, millis: started.elapsed().as_secs_f32() * 1000.0 })
    }
}

#[derive(Default)]
pub struct Monitor {
    history: History,
    alerts: Alerts,
    latest: Option<Snapshot>,
}

impl Monitor {
    /// Records a reading taken at `now` (milliseconds since 1970). Returns it with the alerts that it starts.
    pub fn record(&mut self, reading: Reading, now: u64, settings: &AlertSettings) -> (Snapshot, Vec<Alert>) {
        let snapshot = Snapshot {
            time: now,
            system: reading.raw.system,
            workloads: reading.workloads,
            gpu: reading.raw.gpu,
            limited_processes: reading.raw.processes.iter().filter(|p| p.limited).count(),
            sampling_millis: reading.millis,
        };
        self.history.add(&snapshot);
        let raised = self.alerts.update(&snapshot, settings);
        self.latest = Some(snapshot.clone());
        (snapshot, raised)
    }

    pub fn latest(&self) -> Option<&Snapshot> {
        self.latest.as_ref()
    }

    pub fn history(&self, workload: Option<&str>, range: Range) -> Vec<Point> {
        let now = self.latest.as_ref().map_or(0, |s| s.time);
        self.history.points(workload, range, now)
    }

    pub fn alerts(&self) -> Vec<Alert> {
        self.alerts.log()
    }

    pub fn clear_ended_alerts(&mut self) {
        self.alerts.clear_ended();
    }
}

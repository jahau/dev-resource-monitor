//! Resource use over time, in memory only. Recent samples are kept as they are, older ones as averages
//! per minute.

use std::collections::VecDeque;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::model::Snapshot;

const MINUTE: u64 = 60_000;
const RECENT: u64 = 60 * MINUTE;
const LONG: u64 = 24 * 60 * MINUTE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Range {
    #[serde(rename = "5m")]
    FiveMinutes,
    #[serde(rename = "1h")]
    Hour,
    #[serde(rename = "24h")]
    Day,
}

impl Range {
    pub fn millis(self) -> u64 {
        match self {
            Range::FiveMinutes => 5 * MINUTE,
            Range::Hour => RECENT,
            Range::Day => LONG,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    pub time: u64,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
}

#[derive(Clone, Debug)]
struct Entry {
    time: u64,
    cpu: f32,
    memory: u64,
    workloads: Vec<(Arc<str>, f32, u64)>,
}

#[derive(Debug, Default)]
pub struct History {
    recent: VecDeque<Entry>,
    minutes: VecDeque<Entry>,
    /// Samples of the minute that has not ended yet.
    current: Vec<Entry>,
}

impl History {
    pub fn add(&mut self, snapshot: &Snapshot) {
        // After the clock was set back, old entries would be in the future.
        if self.recent.back().is_some_and(|last| last.time > snapshot.time) {
            *self = Self::default();
        }
        let entry = Entry {
            time: snapshot.time,
            cpu: snapshot.system.cpu_percent,
            memory: snapshot.system.memory_used,
            workloads: snapshot.workloads.iter().map(|w| (self.name(&w.id), w.cpu_percent, w.memory_bytes)).collect(),
        };
        if self.current.first().is_some_and(|first| first.time / MINUTE != entry.time / MINUTE) {
            let minute = average(&self.current);
            self.minutes.push_back(minute);
            self.current.clear();
        }
        self.current.push(entry.clone());
        self.recent.push_back(entry);
        drop_older(&mut self.recent, snapshot.time.saturating_sub(RECENT));
        drop_older(&mut self.minutes, snapshot.time.saturating_sub(LONG));
    }

    /// The use of one workload, or of the whole computer. A workload that was not running used nothing.
    pub fn points(&self, workload: Option<&str>, range: Range, now: u64) -> Vec<Point> {
        let from = now.saturating_sub(range.millis());
        let unfinished = (range == Range::Day && !self.current.is_empty()).then(|| average(&self.current));
        let entries = if range == Range::Day { &self.minutes } else { &self.recent };
        entries
            .iter()
            .chain(unfinished.iter())
            .filter(|e| e.time >= from)
            .map(|e| {
                let (cpu_percent, memory_bytes) = match workload {
                    None => (e.cpu, e.memory),
                    Some(id) => {
                        e.workloads.iter().find(|(name, ..)| &**name == id).map_or((0.0, 0), |(_, cpu, memory)| (*cpu, *memory))
                    }
                };
                Point { time: e.time, cpu_percent, memory_bytes }
            })
            .collect()
    }

    /// Reuses the text of a workload's id from the previous sample.
    fn name(&self, id: &str) -> Arc<str> {
        self.recent
            .back()
            .and_then(|e| e.workloads.iter().find(|(name, ..)| &**name == id))
            .map_or_else(|| Arc::from(id), |(name, ..)| Arc::clone(name))
    }
}

fn drop_older(entries: &mut VecDeque<Entry>, limit: u64) {
    while entries.front().is_some_and(|e| e.time < limit) {
        entries.pop_front();
    }
}

fn average(entries: &[Entry]) -> Entry {
    let count = entries.len().max(1);
    let mut workloads: Vec<(Arc<str>, f32, u64)> = Vec::new();
    for (id, cpu, memory) in entries.iter().flat_map(|e| &e.workloads) {
        match workloads.iter_mut().find(|(name, ..)| name == id) {
            Some(sum) => {
                sum.1 += cpu;
                sum.2 += memory;
            }
            None => workloads.push((Arc::clone(id), *cpu, *memory)),
        }
    }
    for (_, cpu, memory) in &mut workloads {
        *cpu /= count as f32;
        *memory /= count as u64;
    }
    Entry {
        time: entries.last().map_or(0, |e| e.time),
        cpu: entries.iter().map(|e| e.cpu).sum::<f32>() / count as f32,
        memory: entries.iter().map(|e| e.memory).sum::<u64>() / count as u64,
        workloads,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, GpuStatus, SystemUsage, Workload};

    fn snapshot(time: u64, cpu: f32, workload: Option<(&str, f32, u64)>) -> Snapshot {
        Snapshot {
            time,
            system: SystemUsage { cpu_percent: cpu, memory_used: 1000, ..SystemUsage::default() },
            workloads: workload
                .map(|(id, cpu_percent, memory_bytes)| Workload {
                    id: id.to_owned(),
                    category: Category::Node,
                    name: id.to_owned(),
                    project: None,
                    cpu_percent,
                    memory_bytes,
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

    #[test]
    fn a_workload_has_its_own_history() {
        let mut history = History::default();
        history.add(&snapshot(1000, 10.0, None));
        history.add(&snapshot(3000, 20.0, Some(("web", 5.0, 70))));
        let all = history.points(None, Range::FiveMinutes, 3000);
        assert_eq!(all.iter().map(|p| p.cpu_percent).collect::<Vec<_>>(), [10.0, 20.0]);
        let web = history.points(Some("web"), Range::FiveMinutes, 3000);
        assert_eq!(web[0], Point { time: 1000, cpu_percent: 0.0, memory_bytes: 0 });
        assert_eq!(web[1], Point { time: 3000, cpu_percent: 5.0, memory_bytes: 70 });
    }

    #[test]
    fn older_samples_become_minutes_and_memory_use_is_bounded() {
        let mut history = History::default();
        let interval = 10_000;
        let end = 26 * 60 * MINUTE;
        for time in (0..=end).step_by(interval as usize) {
            history.add(&snapshot(time, if time % 20_000 == 0 { 0.0 } else { 100.0 }, Some(("web", 2.0, 40))));
        }
        assert_eq!(history.recent.len() as u64, RECENT / interval + 1);
        assert!(history.minutes.len() <= 24 * 60 + 1);
        assert_eq!(history.points(None, Range::FiveMinutes, end).len(), 31);
        let day = history.points(None, Range::Day, end);
        assert!((1440..=1442).contains(&day.len()), "{}", day.len());
        assert!((day[0].cpu_percent - 50.0).abs() < 0.01);
        assert_eq!(history.points(Some("web"), Range::Day, end)[5].memory_bytes, 40);
    }

    #[test]
    fn a_clock_set_back_starts_over() {
        let mut history = History::default();
        history.add(&snapshot(500_000, 1.0, None));
        history.add(&snapshot(100_000, 2.0, None));
        assert_eq!(history.points(None, Range::Hour, 100_000).len(), 1);
    }
}

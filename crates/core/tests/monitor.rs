//! The whole chain with made-up readings: missing permissions, missing metrics and failures.

use dev_resource_core::collector::{RawProcess, RawSample, Source};
use dev_resource_core::history::Range;
use dev_resource_core::model::{Category, GpuInfo, GpuStatus, SystemUsage};
use dev_resource_core::monitor::{Monitor, Reading};
use dev_resource_core::settings::Settings;

struct Script(Vec<Result<RawSample, String>>);

impl Source for Script {
    fn sample(&mut self) -> Result<RawSample, String> {
        self.0.remove(0)
    }
}

fn process(pid: u32, name: &str, limited: bool) -> RawProcess {
    RawProcess {
        pid,
        name: name.to_owned(),
        start_time: 1,
        cpu_percent: 2.5,
        memory_bytes: 1 << 28,
        limited,
        ..RawProcess::default()
    }
}

fn sample(processes: Vec<RawProcess>, gpu: GpuStatus) -> RawSample {
    RawSample {
        system: SystemUsage {
            cpu_percent: 40.0,
            logical_cpus: 8,
            memory_used: 6 << 30,
            memory_total: 16 << 30,
            swap_used: 0,
            swap_total: 0,
        },
        processes,
        gpu,
    }
}

fn no_gpu() -> GpuStatus {
    GpuStatus::Unavailable { reason: "No graphics processor with readings was found.".to_owned() }
}

#[test]
fn processes_without_permission_are_still_counted() {
    let raw = sample(vec![process(1, "postgres", true), process(2, "node", false), process(3, "", true)], no_gpu());
    let mut monitor = Monitor::default();
    let (snapshot, _) = monitor.record(Reading::take(&mut Script(vec![Ok(raw)])).unwrap(), 5_000, &Settings::default().alerts);
    assert_eq!(snapshot.limited_processes, 2);
    let database = snapshot.workloads.iter().find(|w| w.category == Category::Databases).unwrap();
    assert!(database.processes[0].limited);
    assert_eq!(database.memory_bytes, 1 << 28);
}

#[test]
fn a_failed_reading_does_not_disturb_the_next_one() {
    let good = || Ok(sample(vec![process(1, "node", false)], no_gpu()));
    let mut source = Script(vec![good(), Err("no access".to_owned()), good()]);
    let mut monitor = Monitor::default();
    let mut sample =
        |monitor: &mut Monitor, now| Reading::take(&mut source).map(|r| monitor.record(r, now, &Settings::default().alerts));
    assert!(sample(&mut monitor, 1_000).is_ok());
    assert_eq!(sample(&mut monitor, 3_000).err().unwrap(), "no access");
    assert_eq!(monitor.latest().unwrap().time, 1_000);
    assert!(sample(&mut monitor, 5_000).is_ok());
    assert_eq!(monitor.history(Some("Node.js"), Range::FiveMinutes).len(), 2);
}

/// The interface is developed and tested against this file, so both sides agree on the format.
#[test]
fn the_interface_format_is_the_documented_one() {
    let gpu = GpuStatus::Available {
        devices: vec![GpuInfo {
            name: "Card".to_owned(),
            usage_percent: Some(12.0),
            memory_used: None,
            memory_total: Some(8 << 30),
        }],
    };
    let mut vite = process(20, "node", false);
    vite.tool = Some("vite");
    vite.project = Some("shop".to_owned());
    let raw = sample(vec![vite, process(1, "service", true)], gpu);
    let mut monitor = Monitor::default();
    let mut settings = Settings::default();
    settings.alerts.system_cpu.value = 30.0;
    settings.alerts.system_cpu.seconds = 0;
    let (mut snapshot, raised) =
        monitor.record(Reading::take(&mut Script(vec![Ok(raw)])).unwrap(), 1_700_000_000_000, &settings.alerts);
    snapshot.sampling_millis = 7.5;
    let actual = serde_json::to_string_pretty(&serde_json::json!({
        "snapshot": snapshot,
        "history": monitor.history(None, Range::Hour),
        "alerts": raised,
        "settings": Settings::default(),
    }))
    .unwrap()
        + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/interface.json");
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(path, &actual).unwrap();
    }
    let expected = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    assert_eq!(actual, expected, "run the tests with UPDATE_FIXTURES=1 and update src/types.ts");
}

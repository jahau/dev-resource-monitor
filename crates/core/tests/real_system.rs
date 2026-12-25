//! Runs the real collector on the computer that runs the tests, without elevated rights.

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use dev_resource_core::collector::{Source, SystemSource};
use dev_resource_core::model::Category;
use dev_resource_core::monitor::{Monitor, Reading};
use dev_resource_core::settings::Settings;

struct Helper(Child);

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Not a test: when a copy of this program is started with the variable set, it uses CPU and memory.
#[test]
fn helper_process() {
    if std::env::var_os("DRM_TEST_HELPER").is_none() {
        return;
    }
    let memory = vec![1u8; 64 * 1024 * 1024];
    let started = std::time::Instant::now();
    let mut sum = 0u64;
    while started.elapsed() < Duration::from_secs(60) {
        sum = memory.iter().fold(sum, |s, b| s.wrapping_add(u64::from(*b)));
        std::hint::black_box(sum);
    }
}

/// The acceptance criterion: a development workload is found with its CPU and memory use.
#[test]
fn a_running_workload_is_identified_and_measured() {
    let folder = std::env::temp_dir().join(format!("drm-real-{}", std::process::id()));
    let project = folder.join("sample-shop");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(project.join("package.json"), "{}").unwrap();
    let suffix = std::env::consts::EXE_SUFFIX;
    let start = |name: &str| {
        let program = folder.join(format!("{name}{suffix}"));
        std::fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
        let child = Command::new(program)
            .args(["helper_process", "--exact", "--nocapture", "--", "--password=synthetic-secret"])
            .env("DRM_TEST_HELPER", "synthetic-environment-secret")
            .current_dir(&project)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        Helper(child)
    };
    let node = start("node");
    let postgres = start("postgres");
    std::thread::sleep(Duration::from_millis(500));

    let mut source = SystemSource::new().unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    let (snapshot, _) = Monitor::default().record(Reading::take(&mut source).unwrap(), 1, &Settings::default().alerts);
    let text = serde_json::to_string(&snapshot).unwrap();
    drop((node, postgres));
    let _ = std::fs::remove_dir_all(&folder);

    let find = |category, name: &str| {
        snapshot
            .workloads
            .iter()
            .find(|w| w.category == category && w.name == name)
            .unwrap_or_else(|| panic!("{name} was not found"))
    };
    let shop = snapshot.workloads.iter().find(|w| w.project.as_deref() == Some("sample-shop")).expect("the project was found");
    for workload in [shop, find(Category::Databases, "PostgreSQL")] {
        assert!(workload.cpu_percent > 0.1, "{} uses {} % CPU", workload.name, workload.cpu_percent);
        assert!(workload.memory_bytes > 60 * 1024 * 1024, "{} uses {} bytes", workload.name, workload.memory_bytes);
    }
    assert_eq!(shop.category, Category::Node);

    // Neither arguments nor environment variables nor paths are in what the interface receives.
    for secret in ["synthetic-secret", "synthetic-environment-secret", "helper_process", "DRM_TEST_HELPER"] {
        assert!(!text.contains(secret), "{secret} leaked");
    }
    assert!(!text.contains(&folder.file_name().unwrap().to_string_lossy().into_owned()), "a path leaked");
}

#[test]
fn readings_are_plausible() {
    let mut source = SystemSource::new().unwrap();
    std::thread::sleep(Duration::from_millis(300));
    let sample = source.sample().unwrap();
    assert!(sample.system.memory_used > 0 && sample.system.memory_used <= sample.system.memory_total);
    assert!((0.0..=100.0).contains(&sample.system.cpu_percent));
    assert!(sample.processes.len() > 3);
    assert!(sample.processes.iter().any(|p| p.pid == std::process::id() && !p.limited));
}

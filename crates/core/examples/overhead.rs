//! Measures what sampling costs on this computer: `cargo run --release --example overhead`.
//! Prints numbers only, no process names.

use std::time::Duration;

use dev_resource_core::{
    collector::SystemSource,
    monitor::{Monitor, Reading},
    settings::Settings,
};

fn main() -> Result<(), String> {
    const SAMPLES: u32 = 15;
    let interval = Duration::from_secs(2);
    let mut source = SystemSource::new()?;
    let mut monitor = Monitor::default();
    let settings = Settings::default().alerts;
    // The first samples look up every process and the graphics processors once.
    for i in 0..3 {
        std::thread::sleep(interval);
        monitor.record(Reading::take(&mut source)?, i, &settings);
    }
    let mut times = Vec::new();
    let mut processes = 0;
    for i in 0..SAMPLES {
        std::thread::sleep(interval);
        let (snapshot, _) = monitor.record(Reading::take(&mut source)?, u64::from(i) * 2000, &settings);
        processes = snapshot.workloads.iter().map(|w| w.process_count).sum();
        times.push(snapshot.sampling_millis);
    }
    times.sort_by(f32::total_cmp);
    let average = times.iter().sum::<f32>() / times.len() as f32;
    println!("{processes} processes, {SAMPLES} samples every {} s", interval.as_secs());
    println!("median {:.1} ms, longest {:.1} ms per sample", times[times.len() / 2], times[times.len() - 1]);
    println!("{:.2} % of one logical CPU", average / 1000.0 / interval.as_secs_f32() * 100.0);
    Ok(())
}

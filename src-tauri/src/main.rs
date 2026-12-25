// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Desktop shell around `dev-resource-core`.
//!
//! One thread takes samples and sends them to the window as events. The window can call four commands:
//! read the current state, read history, save settings and clear ended alerts. There is no command that
//! touches a process.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dev_resource_core::alerts::Alert;
use dev_resource_core::collector::{Source, SystemSource};
use dev_resource_core::history::{Point, Range};
use dev_resource_core::model::Snapshot;
use dev_resource_core::monitor::{Monitor, Reading};
use dev_resource_core::settings::{Settings, Store};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_notification::NotificationExt;

struct AppState {
    store: Store,
    settings: Mutex<Settings>,
    /// Wakes the sampling thread when the interval changes.
    settings_changed: Condvar,
    settings_problem: Option<String>,
    monitor: Mutex<Monitor>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Sample {
    snapshot: Snapshot,
    alerts: Vec<Alert>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Start {
    version: &'static str,
    settings: Settings,
    settings_problem: Option<String>,
    sample: Option<Sample>,
}

/// A panic while the lock was held leaves usable data: every change is complete on its own.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
fn start(state: State<'_, AppState>) -> Start {
    let monitor = lock(&state.monitor);
    Start {
        version: env!("CARGO_PKG_VERSION"),
        settings: *lock(&state.settings),
        settings_problem: state.settings_problem.clone(),
        sample: monitor.latest().map(|s| Sample { snapshot: s.clone(), alerts: monitor.alerts() }),
    }
}

#[tauri::command]
fn history(state: State<'_, AppState>, workload: Option<String>, range: Range) -> Vec<Point> {
    lock(&state.monitor).history(workload.as_deref(), range)
}

#[tauri::command]
fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    state.store.save(&settings)?;
    *lock(&state.settings) = settings;
    state.settings_changed.notify_all();
    Ok(())
}

#[tauri::command]
fn clear_ended_alerts(state: State<'_, AppState>) -> Vec<Alert> {
    let mut monitor = lock(&state.monitor);
    monitor.clear_ended_alerts();
    monitor.alerts()
}

/// Samples until the application ends. Problems are shown in the window and tried again.
fn run_sampling(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut source = None;
    loop {
        if let Err(problem) = take_sample(app, &state, &mut source) {
            let _ = app.emit("sample-failed", problem);
        }
        wait_for_next(&state);
    }
}

fn take_sample(app: &AppHandle, state: &AppState, source: &mut Option<SystemSource>) -> Result<(), String> {
    let source: &mut dyn Source = match source {
        Some(source) => source,
        None => {
            let source = source.insert(SystemSource::new()?);
            // CPU use is measured between two readings.
            std::thread::sleep(Duration::from_millis(500));
            source
        }
    };
    let reading = Reading::take(source)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let settings = *lock(&state.settings);
    let mut monitor = lock(&state.monitor);
    let (snapshot, raised) = monitor.record(reading, now, &settings.alerts);
    let sample = Sample { snapshot, alerts: monitor.alerts() };
    drop(monitor);
    let _ = app.emit("sample", sample);
    if settings.alerts.notifications {
        for alert in raised {
            let _ = app.notification().builder().title("Dev Resource Monitor").body(alert.text()).show();
        }
    }
    Ok(())
}

fn wait_for_next(state: &AppState) {
    let settings = lock(&state.settings);
    let interval = Duration::from_secs(u64::from(settings.interval_seconds));
    drop(state.settings_changed.wait_timeout(settings, interval));
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let store = Store::new(&app.path().app_config_dir()?);
            let (settings, settings_problem) = store.load();
            app.manage(AppState {
                store,
                settings: Mutex::new(settings),
                settings_changed: Condvar::new(),
                settings_problem,
                monitor: Mutex::new(Monitor::default()),
            });
            let handle = app.handle().clone();
            std::thread::Builder::new().name("sampling".to_owned()).spawn(move || run_sampling(&handle))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![start, history, save_settings, clear_ended_alerts])
        .run(tauri::generate_context!())
        .expect("error while running Dev Resource Monitor");
}

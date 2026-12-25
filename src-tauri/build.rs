fn main() {
    // Declaring the app's commands makes each one need an explicit permission in capabilities/main.json.
    let manifest = tauri_build::AppManifest::new().commands(&["start", "history", "save_settings", "clear_ended_alerts"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest)).expect("failed to run tauri-build");
}

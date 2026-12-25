//! User settings, stored as one JSON file with a version number.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const CURRENT_VERSION: u32 = 1;

/// An alert when a value stays at or above a limit for some time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Limit {
    pub enabled: bool,
    /// Per cent of the whole computer, or gigabytes (1024³ bytes) for [`AlertSettings::workload_memory`].
    pub value: f32,
    pub seconds: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AlertSettings {
    pub system_cpu: Limit,
    pub system_memory: Limit,
    pub workload_cpu: Limit,
    pub workload_memory: Limit,
    /// Also show alerts as notifications of the operating system.
    pub notifications: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub version: u32,
    pub interval_seconds: u32,
    pub alerts: AlertSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: CURRENT_VERSION,
            interval_seconds: 2,
            alerts: AlertSettings {
                system_cpu: Limit { enabled: true, value: 90.0, seconds: 60 },
                system_memory: Limit { enabled: true, value: 90.0, seconds: 30 },
                workload_cpu: Limit { enabled: false, value: 50.0, seconds: 120 },
                workload_memory: Limit { enabled: true, value: 4.0, seconds: 60 },
                notifications: true,
            },
        }
    }
}

impl Settings {
    pub fn check(&self) -> Result<(), String> {
        if self.version != CURRENT_VERSION {
            return Err(format!(
                "The settings have version {}, but this application uses version {CURRENT_VERSION}.",
                self.version
            ));
        }
        if !(1..=60).contains(&self.interval_seconds) {
            return Err("The interval must be between 1 and 60 seconds.".to_owned());
        }
        let alerts = &self.alerts;
        for limit in [alerts.system_cpu, alerts.system_memory, alerts.workload_cpu] {
            check_limit(limit, 1.0, 100.0, "per cent")?;
        }
        check_limit(alerts.workload_memory, 0.1, 4096.0, "GB")
    }

    /// Reads settings of any known version. Later versions add their conversion steps here.
    fn parse(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        let damaged = |_| "The settings file is damaged.".to_owned();
        let header: Header = serde_json::from_str(text).map_err(damaged)?;
        if header.version > CURRENT_VERSION {
            return Err(format!(
                "The settings file was written by a newer version of the application (format {}).",
                header.version
            ));
        }
        let settings: Self = serde_json::from_str(text).map_err(damaged)?;
        settings.check()?;
        Ok(settings)
    }
}

fn check_limit(limit: Limit, min: f32, max: f32, unit: &str) -> Result<(), String> {
    if !(min..=max).contains(&limit.value) {
        return Err(format!("The limit must be between {min} and {max} {unit}."));
    }
    if limit.seconds > 3600 {
        return Err("The waiting time can be at most 3600 seconds.".to_owned());
    }
    Ok(())
}

/// The settings file.
#[derive(Clone, Debug)]
pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(folder: &Path) -> Self {
        Self { path: folder.join("settings.json") }
    }

    /// The stored settings, or the defaults with the reason why the file could not be used.
    pub fn load(&self) -> (Settings, Option<String>) {
        let result = match fs::read_to_string(&self.path) {
            Ok(text) => Settings::parse(&text),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return (Settings::default(), None),
            Err(_) => Err("The settings file cannot be read.".to_owned()),
        };
        match result {
            Ok(settings) => (settings, None),
            Err(problem) => (
                Settings::default(),
                Some(format!(
                    "{problem} The default settings are in use. The file is kept as settings.old.json when you save new ones."
                )),
            ),
        }
    }

    pub fn save(&self, settings: &Settings) -> Result<(), String> {
        settings.check()?;
        self.write(settings).map_err(|e| format!("The settings could not be saved: {e}"))
    }

    fn write(&self, settings: &Settings) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        // A file that this version cannot read may belong to a newer one.
        if fs::read_to_string(&self.path).is_ok_and(|text| Settings::parse(&text).is_err()) {
            fs::rename(&self.path, self.path.with_file_name("settings.old.json"))?;
        }
        let temporary = self.path.with_file_name("settings.new.json");
        let mut file = fs::File::create(&temporary)?;
        file.write_all(serde_json::to_string_pretty(settings)?.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        fs::rename(temporary, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("drm-settings-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let folder = Folder::new("round");
        let store = Store::new(&folder.0);
        assert_eq!(store.load(), (Settings::default(), None));
        let mut settings = Settings { interval_seconds: 5, ..Settings::default() };
        settings.alerts.workload_memory.value = 2.5;
        store.save(&settings).unwrap();
        assert_eq!(store.load(), (settings, None));
        assert!(fs::read_to_string(folder.0.join("settings.json")).unwrap().contains("\"version\": 1"));
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    #[test]
    fn unusable_files_are_explained_and_kept() {
        let folder = Folder::new("bad");
        fs::create_dir_all(&folder.0).unwrap();
        let store = Store::new(&folder.0);
        let newer = r#"{"version": 2, "somethingNew": true}"#;
        for (text, expected) in [(newer, "newer version"), ("{", "damaged"), ("{}", "damaged"), (r#"{"version": 1}"#, "damaged")]
        {
            fs::write(folder.0.join("settings.json"), text).unwrap();
            let (settings, problem) = store.load();
            assert_eq!(settings, Settings::default());
            assert!(problem.unwrap().contains(expected), "{text}");
        }
        fs::write(folder.0.join("settings.json"), newer).unwrap();
        store.save(&Settings::default()).unwrap();
        assert_eq!(fs::read_to_string(folder.0.join("settings.old.json")).unwrap(), newer);
        assert_eq!(store.load().1, None);
    }

    #[test]
    fn values_out_of_range_are_refused() {
        let folder = Folder::new("range");
        let store = Store::new(&folder.0);
        let change = |f: fn(&mut Settings)| {
            let mut s = Settings::default();
            f(&mut s);
            s
        };
        for bad in [
            change(|s| s.interval_seconds = 0),
            change(|s| s.interval_seconds = 61),
            change(|s| s.version = 9),
            change(|s| s.alerts.system_cpu.value = 0.0),
            change(|s| s.alerts.system_memory.value = f32::NAN),
            change(|s| s.alerts.workload_memory.value = 5000.0),
            change(|s| s.alerts.workload_cpu.seconds = 9999),
        ] {
            assert!(store.save(&bad).is_err(), "{bad:?}");
        }
        assert!(!folder.0.exists());
    }
}

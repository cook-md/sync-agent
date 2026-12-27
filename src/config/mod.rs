pub mod constants;
pub mod paths;
pub mod settings;

use crate::error::Result;
use std::sync::{Arc, Mutex};

pub use paths::AppPaths;
pub use settings::Settings;

pub struct Config {
    paths: AppPaths,
    settings: Arc<Mutex<Settings>>,
}

impl Config {
    pub fn new() -> Result<Self> {
        let paths = AppPaths::new()?;
        let settings = Settings::load(&paths.settings_file)?;

        Ok(Config {
            paths,
            settings: Arc::new(Mutex::new(settings)),
        })
    }

    /// A config that keeps its files in `dir`, away from the real ones.
    #[cfg(test)]
    pub fn in_dir(dir: &std::path::Path) -> Self {
        let file = |name: &str| dir.join(name);
        Config {
            paths: AppPaths {
                config_dir: dir.to_path_buf(),
                data_dir: dir.to_path_buf(),
                settings_file: file("settings.json"),
                session_file: file("session.json"),
                profile_file: file("profile.json"),
                database_file: file("sync.db"),
                updates_file: file("updates.json"),
                log_file: file("cook-sync.log"),
                pid_file: file("cook-sync.pid"),
            },
            settings: Arc::new(Mutex::new(Settings::default())),
        }
    }

    pub fn paths(&self) -> Arc<AppPaths> {
        Arc::new(self.paths.clone())
    }

    pub fn settings(&self) -> Arc<Mutex<Settings>> {
        Arc::clone(&self.settings)
    }

    pub fn update_settings<F>(&self, updater: F) -> Result<()>
    where
        F: FnOnce(&mut Settings),
    {
        let mut settings = self.settings.lock().unwrap();
        updater(&mut settings);
        settings.save(&self.paths.settings_file)?;
        Ok(())
    }
}

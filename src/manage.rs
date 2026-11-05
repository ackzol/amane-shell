pub mod config {
    use std::error::Error;

    use crate::core::{
        config::{Config, parser},
        service::ConfigService,
    };

    /// Load configuration from the configured file or defaults.
    pub fn load() -> Result<Config, Box<dyn Error>> {
        parser::load_default()
    }

    /// Get the currently active application configuration.
    pub fn current() -> Config {
        ConfigService::load()
    }

    /// Reload configuration from disk.
    pub fn reload() -> Result<(), Box<dyn Error>> {
        ConfigService::reload()
    }

    /// Update the active configuration.
    pub fn update<F>(callback: F)
    where
        F: FnOnce(&mut Config),
    {
        ConfigService::update(callback);
    }
}

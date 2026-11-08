use std::sync::{Arc, OnceLock, RwLock};

use crate::core::config::{Config, parser};

static CONFIG: OnceLock<Arc<RwLock<Config>>> = OnceLock::new();

pub struct ConfigService;

impl ConfigService {
    /// Initializes the global configuration service.
    ///
    /// Returns an error if the service has already been initialized.
    pub fn initialize(config: Config) -> Result<(), &'static str> {
        CONFIG
            .set(Arc::new(RwLock::new(config)))
            .map_err(|_| "Configuration service has already been initialized")
    }

    /// Loads the default configuration and initializes the service.
    pub fn initialize_default() -> Result<(), Box<dyn std::error::Error>> {
        let config = parser::load_default()?;

        Self::initialize(config).map_err(|error| -> Box<dyn std::error::Error> { error.into() })?;

        Ok(())
    }

    /// Returns a shared reference to the configuration storage.
    pub fn get() -> Arc<RwLock<Config>> {
        CONFIG
            .get()
            .expect("Configuration service has not been initialized")
            .clone()
    }

    /// Returns an owned snapshot of the current configuration.
    ///
    /// The lock is released immediately after cloning.
    pub fn load() -> Config {
        Self::get()
            .read()
            .expect("Configuration lock is poisoned")
            .clone()
    }

    /// Updates the configuration using a mutable callback.
    pub fn update<F>(callback: F)
    where
        F: FnOnce(&mut Config),
    {
        let config = Self::get();

        let mut config = config.write().expect("Configuration lock is poisoned");

        callback(&mut config);
    }

    /// Reloads configuration from the default configuration file.
    ///
    /// Existing readers will observe the updated configuration.
    pub fn reload() -> Result<(), Box<dyn std::error::Error>> {
        // Parse first. If parsing fails, the active config remains untouched.
        let mut new_config = crate::core::config::parser::load_default()?;

        new_config.normalize();

        let config = Self::get();

        *config
            .write()
            .map_err(|error| std::io::Error::other(error.to_string()))? = new_config;

        Ok(())
    }

    
}

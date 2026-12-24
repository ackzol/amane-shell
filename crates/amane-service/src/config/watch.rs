use std::{
    error::Error,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};

use super::{parser, service::ConfigService};
use chrono::Local;
use notify::{Event, EventKind, RecursiveMode, Watcher, recommended_watcher};

const DEBOUNCE: Duration = Duration::from_millis(300);

static RELOAD_COUNT: AtomicU64 = AtomicU64::new(0);

pub struct ConfigWatcher;

impl ConfigWatcher {
    /// Starts the configuration watcher with an application reload callback.
    pub fn start<F>(reload: F) -> Result<(), Box<dyn Error>>
    where
        F: Fn() + Send + Sync + 'static,
    {
        let directory = parser::config_directory()?;
        std::fs::create_dir_all(&directory)?;

        let (sender, receiver) = mpsc::channel();

        let mut watcher = recommended_watcher(move |event: notify::Result<Event>| {
            match &event {
                Ok(event) => {
                    println!(
                        "[Amane] FS Event: {:?} | Paths: {:?}",
                        event.kind, event.paths
                    );
                }
                Err(error) => {
                    eprintln!("[Amane] Watcher error: {error}");
                }
            }

            let _ = sender.send(event);
        })?;

        watcher.watch(&directory, RecursiveMode::NonRecursive)?;

        println!(
            "[Amane] [{}] Configuration watcher started.",
            Self::timestamp()
        );

        let reload = std::sync::Arc::new(reload);

        thread::Builder::new()
            .name("amane-config-watcher".into())
            .spawn(move || {
                // Keep the filesystem watcher alive.
                let _watcher = watcher;

                loop {
                    match receiver.recv() {
                        Ok(Ok(event)) if Self::is_config_event(&event) => {
                            loop {
                                match receiver.recv_timeout(DEBOUNCE) {
                                    Ok(Ok(event)) if Self::is_config_event(&event) => {
                                        continue;
                                    }
                                    Ok(_) => {
                                        // Ignore access events and watcher errors.
                                    }
                                    Err(RecvTimeoutError::Timeout) => break,
                                    Err(RecvTimeoutError::Disconnected) => return,
                                }
                            }

                            Self::reload(reload.as_ref());
                        }

                        Ok(Err(error)) => {
                            eprintln!("[Amane] [{}] Watcher error: {}", Self::timestamp(), error);
                        }

                        Ok(Ok(_)) => {}

                        Err(_) => return,
                    }
                }
            })?;

        Ok(())
    }

    /// Checks whether an event belongs to an Amane config file.

    fn is_config_event(event: &Event) -> bool {
        // Ignore access events, especially Open and Close.
        // Reading config.toml must not trigger another reload.
        if !matches!(
            event.kind,
            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
        ) {
            return false;
        }

        event.paths.iter().any(|path| {
            path.extension()
                .is_some_and(|extension| extension == "toml")
        })
    }

    /// Reloads configuration and invokes application initialization.
    fn reload(initialize: &(dyn Fn() + Send + Sync)) {
        let started = Instant::now();
        let timestamp = Self::timestamp();

        println!("\n[Amane] [{timestamp}] Configuration change detected.");
        println!("[Amane] Reloading configuration...");

        if let Err(error) = ConfigService::reload() {
            eprintln!("[Amane] [{timestamp}] Configuration reload failed: {error}");

            println!("[Amane] Reload aborted. Previous configuration remains active.\n");

            return;
        }

        println!("[Amane] Configuration loaded successfully.");
        println!("[Amane] Reinitializing system components...");

        initialize();

        let count = RELOAD_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        let elapsed = started.elapsed();

        println!(
            "[Amane] ==================================================\n[Amane] Reload completed successfully.\n[Amane] Time       : {}\n[Amane] Reload     : #{}[Amane] Duration   : {:.2} ms\n[Amane] Status     : SUCCESS\n[Amane] ==================================================\n",
            Self::timestamp(),
            count,
            elapsed.as_secs_f64() * 1000.0,
        );
    }

    /// Returns the current local timestamp.
    fn timestamp() -> String {
        Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string()
    }

    /// Returns the number of successful reloads.
    pub fn reload_count() -> u64 {
        RELOAD_COUNT.load(Ordering::Relaxed)
    }
}

use std::{
    error::Error,
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::Duration,
};

use notify::{Event, RecursiveMode, Watcher, recommended_watcher};

use crate::{
    components::System,
    core::{config::parser, service::ConfigService},
};

const DEBOUNCE: Duration = Duration::from_millis(300);

pub struct ConfigWatcher;

impl ConfigWatcher {
    pub fn start() -> Result<(), Box<dyn Error>> {
        let directory = parser::config_directory()?;

        std::fs::create_dir_all(&directory)?;

        let (sender, receiver) = mpsc::channel();

        let mut watcher = recommended_watcher(move |event| {
            let _ = sender.send(event);
        })?;

        watcher.watch(&directory, RecursiveMode::NonRecursive)?;

        thread::Builder::new()
            .name("amane-config-watcher".into())
            .spawn(move || {
                // Keep the watcher alive for the lifetime of this thread.
                let _watcher = watcher;

                loop {
                    match receiver.recv() {
                        Ok(Ok(event)) if Self::is_config_event(&event) => {
                            // Collect subsequent filesystem events into one reload.
                            loop {
                                match receiver.recv_timeout(DEBOUNCE) {
                                    Ok(_) => continue,
                                    Err(RecvTimeoutError::Timeout) => break,
                                    Err(RecvTimeoutError::Disconnected) => return,
                                }
                            }

                            Self::reload();
                        }

                        Ok(Err(error)) => {
                            eprintln!("[Amane] Config watcher error: {error}");
                        }

                        Ok(Ok(_)) => {}

                        Err(_) => return,
                    }
                }
            })?;

        Ok(())
    }

    fn is_config_event(event: &Event) -> bool {
        event.paths.iter().any(|path| {
            matches!(
                path.extension().and_then(|extension| extension.to_str()),
                Some("toml" | "lua")
            )
        })
    }

    fn reload() {
        match ConfigService::reload() {
            Ok(()) => {
                System::initialize();

                println!("[Amane] Configuration reloaded successfully.");
            }

            Err(error) => {
                eprintln!("[Amane] Configuration reload failed: {error}");
            }
        }
    }
}

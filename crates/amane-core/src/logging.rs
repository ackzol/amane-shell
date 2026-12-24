
use std::io::Write;
use std::sync::OnceLock;

use env_logger::{Builder, Env, Target};
use log::LevelFilter;

static LOGGER: OnceLock<()> = OnceLock::new();

#[derive(Debug, Clone, Copy)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl From<LogLevel> for LevelFilter {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Error => Self::Error,
            LogLevel::Warn => Self::Warn,
            LogLevel::Info => Self::Info,
            LogLevel::Debug => Self::Debug,
            LogLevel::Trace => Self::Trace,
        }
    }
}

pub struct Logging;

impl Logging {
    pub fn initialize() {
        init();
    }

    pub fn with_level(level: LogLevel) {
        init_with_level(level);
    }

    pub fn set_level(level: LogLevel) {
        set_level(level);
    }
}

pub fn init() {
    init_with_level(LogLevel::Info);
}

pub fn init_with_level(level: LogLevel) {
    LOGGER.get_or_init(|| {
        let mut builder = Builder::from_env(
            Env::default()
                .filter_or("RUST_LOG", "info"),
        );

        builder
            .filter_level(level.into())
            .target(Target::Stderr)
            .format(|buf, record| {
                let timestamp = buf.timestamp_millis();

                writeln!(
                    buf,
                    "[{timestamp}] [{:<5}] [{}] {}",
                    record.level(),
                    record.module_path().unwrap_or("amane_wallx"),
                    record.args()
                )
            });

        // Ignore initialization errors if another logger was
        // already installed by the host application.
        let _ = builder.try_init();
    });
}

pub fn set_level(level: LogLevel) {
    log::set_max_level(level.into());
}

pub use log::{debug, error, info, trace, warn};

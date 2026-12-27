use std::{
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::Duration,
};

use amane::Service;
use amane_panels::Panels;
use amane_wallx::WallX as WallXBackend;

const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

/// Shared WallX backend.
pub(super) static BACKEND: OnceLock<Arc<WallXBackend>> = OnceLock::new();

/// Shared UI-facing WallX facade.
static WALLX_INSTANCE: OnceLock<WallX> = OnceLock::new();

/// UI-facing facade.
pub struct WallX {
    pub id: String,
}

/// Reactive desktop wallpaper state.
pub struct WallpaperSurface {
    pub path: Option<PathBuf>,
}

impl Service for WallpaperSurface {
    fn new() -> Self {
        Self { path: None }
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

impl WallpaperSurface {
    pub fn set(path: Option<PathBuf>) {
        Self::write().path = path;
    }
}

impl Service for WallX {
    fn new() -> Self {
        Self {
            id: Panels::GenerateId(),
        }
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

impl WallX {
    /// Initialize the shared backend and facade.
    /// Initialize the shared backend and facade.
    pub fn initialize(backend: Arc<WallXBackend>) -> Result<(), Arc<WallXBackend>> {
        BACKEND.set(backend)?;
    
        let wallx = Self::instance();
    
        Panels::register(
            wallx.id().to_owned(),
            "WallX".to_owned(),
        );
    
        Ok(())
    }

    /// Get the shared facade.
    pub fn instance() -> &'static Self {
        WALLX_INSTANCE.get_or_init(Self::new)
    }

    /// Get the shared backend.
    pub(super) fn backend() -> Option<&'static Arc<WallXBackend>> {
        BACKEND.get()
    }

    /// Stable panel ID.
    pub fn id(&self) -> &str {
        self.id.as_str()
    }
}

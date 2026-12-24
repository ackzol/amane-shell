use std::{
    env,
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::Duration,
};

use amane::Service;
use amane_panels::{Panels, animation::PanelAnimationConfig};
use amane_service::config::{ConfigService, expand_path};
use amane_wallx::{WallX as WallXBackend, Wallpaper};

const WALLPAPER_PANEL_ID: usize = 2;
const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);
static BACKEND: OnceLock<Arc<WallXBackend>> = OnceLock::new();

pub struct WallX;

impl WallX {
    /// Install the one backend instance created by App::load(). Must be called
    /// before the Wally window or IPC handler is used.
    pub fn initialize(backend: Arc<WallXBackend>) -> Result<(), Arc<WallXBackend>> {
        BACKEND.set(backend)
    }

    fn backend() -> Option<&'static Arc<WallXBackend>> {
        BACKEND.get()
    }

    /// Reapply panel animation after configuration reload. Does not rescan files.
    pub fn configure() {
        let config = ConfigService::load();
        Panels::set_animation(
            WALLPAPER_PANEL_ID,
            PanelAnimationConfig::new(config.animation_preset(), config.animation_duration()),
        );
    }

    pub fn load(directory: Option<PathBuf>) -> std::io::Result<()> {
        let directory = directory
            .filter(|path| path.is_dir())
            .or_else(|| {
                env::var_os("Wallpaper")
                    .map(PathBuf::from)
                    .filter(|p| p.is_dir())
            })
            .unwrap_or_else(|| expand_path(&ConfigService::load().wallpaper.folder));
        if !directory.is_dir() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Wallpaper directory does not exist",
            ));
        }
        let backend = Self::backend()
            .ok_or_else(|| std::io::Error::other("WallX backend is not initialized"))?;
        backend
            .refresh(&directory)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        Ok(())
    }

    pub fn wallpapers() -> Vec<Wallpaper> {
        Self::backend()
            .and_then(|backend| backend.state_snapshot().ok())
            .map(|state| state.wallpapers)
            .unwrap_or_default()
    }

    pub fn selected() -> Option<Wallpaper> {
        Self::backend()?.selected().ok().flatten()
    }
    pub fn current() -> Option<Wallpaper> {
        Self::backend()?.current().ok().flatten()
    }
    pub fn total() -> usize {
        Self::backend().and_then(|b| b.total().ok()).unwrap_or(0)
    }

    pub fn select(id: String) -> bool {
        Self::backend()
            .and_then(|backend| backend.select(&id).ok())
            .unwrap_or(false)
    }

    pub fn select_index(index: usize) -> bool {
        let Some(wallpaper) = Self::wallpapers().get(index).cloned() else {
            return false;
        };
        Self::select(wallpaper.id)
    }

    pub fn thumbnail_path(wallpaper: &Wallpaper) -> Option<PathBuf> {
        Self::backend()?.thumbnail_path(wallpaper).ok().flatten()
    }

    pub fn next() -> bool {
        Self::backend()
            .and_then(|b| b.navigate(true).ok())
            .unwrap_or(false)
    }
    pub fn previous() -> bool {
        Self::backend()
            .and_then(|b| b.navigate(false).ok())
            .unwrap_or(false)
    }
    pub fn random() -> bool {
        Self::backend()
            .and_then(|b| b.random().ok())
            .unwrap_or(false)
    }
    pub fn apply() -> Result<Wallpaper, String> {
        Self::backend()
            .ok_or_else(|| "WallX backend is not initialized".to_owned())?
            .apply_selected()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "No wallpaper selected".to_owned())
    }
    pub fn reload() -> Result<(), String> {
        Self::load(None).map_err(|e| e.to_string())
    }

    pub fn clear_selection() {
        if let Some(backend) = Self::backend() {
            let _ = backend.clear_selection();
        }
    }

    /// Load one page of wallpaper metadata from the repository.
    ///
    /// The backend retains only the requested page in its in-memory state.
    pub fn load_page(page: usize) -> bool {
        Self::backend().is_some_and(|backend| backend.load_page(page, 20).is_ok())
    }
}

impl Service for WallX {
    fn new() -> Self {
        Self
    }
    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

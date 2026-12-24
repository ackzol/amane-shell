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
const PAGE_SIZE: usize = 20;

static BACKEND: OnceLock<Arc<WallXBackend>> = OnceLock::new();

/// UI-facing facade for the single shared amane-wallx backend.
pub struct WallX;

/// Reactive state consumed by the per-monitor desktop background window.
/// The service stores only a path; decoded image data remains owned by Amane.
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

impl WallX {
    /// Install the one backend instance created by App::load().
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
                    .filter(|path| path.is_dir())
            })
            .unwrap_or_else(|| expand_path(&ConfigService::load().wallpaper.folder));

        if !directory.is_dir() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Wallpaper directory does not exist: {}", directory.display()),
            ));
        }

        let backend = Self::backend()
            .ok_or_else(|| std::io::Error::other("WallX backend is not initialized"))?;

        backend
            .refresh(&directory)
            .map_err(|error| std::io::Error::other(error.to_string()))?;

        drop(Self::write());
        Ok(())
    }

    /// Returns only the currently loaded repository page, not the whole library.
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
        Self::backend()
            .and_then(|backend| backend.total().ok())
            .unwrap_or(0)
    }

    pub fn select(id: &str) -> bool {
        let selected = Self::backend()
            .and_then(|backend| backend.select(id).ok())
            .unwrap_or(false);
        if selected {
            drop(Self::write());
        }
        selected
    }

    /// Select and immediately apply an image wallpaper.
    pub fn select_and_apply(id: &str) -> Result<Wallpaper, String> {
        if !Self::select(id) {
            return Err("Wallpaper could not be selected".into());
        }
        Self::apply()
    }

    pub fn select_index(index: usize) -> bool {
        let Some(wallpaper) = Self::wallpapers().get(index).cloned() else {
            return false;
        };
        Self::select(&wallpaper.id)
    }

    pub fn thumbnail_path(wallpaper: &Wallpaper) -> Option<PathBuf> {
        Self::backend()?.thumbnail_path(wallpaper).ok().flatten()
    }

    pub fn next() -> bool {
        let changed = Self::backend()
            .and_then(|backend| backend.navigate(true).ok())
            .unwrap_or(false);
        if changed {
            if let Some(page) = Self::backend().and_then(|backend| {
                backend.state_snapshot().ok().map(|state| state.page)
            }) {
                super::browser::WallpaperBrowser::sync_page(page);
            }
            drop(Self::write());
        }
        changed
    }

    pub fn previous() -> bool {
        let changed = Self::backend()
            .and_then(|backend| backend.navigate(false).ok())
            .unwrap_or(false);
        if changed {
            if let Some(page) = Self::backend().and_then(|backend| {
                backend.state_snapshot().ok().map(|state| state.page)
            }) {
                super::browser::WallpaperBrowser::sync_page(page);
            }
            drop(Self::write());
        }
        changed
    }

    pub fn random() -> bool {
        let changed = Self::backend()
            .and_then(|backend| backend.random().ok())
            .unwrap_or(false);
        if changed {
            drop(Self::write());
        }
        changed
    }

    /// apply_selected() updates WallX's current ID. The Amane background
    /// surface is then notified so it can render the selected image path.
    pub fn apply() -> Result<Wallpaper, String> {
        let backend = Self::backend()
            .ok_or_else(|| "WallX backend is not initialized".to_owned())?;

        let selected = backend
            .selected()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "No wallpaper selected".to_owned())?;

        if selected.is_video {
            return Err(
                "Video wallpapers are indexed, but video playback is not implemented yet".into(),
            );
        }

        if !selected.path.is_file() {
            return Err(format!(
                "Wallpaper file no longer exists: {}",
                selected.path.display()
            ));
        }

        let wallpaper = backend
            .apply_selected()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "No wallpaper selected".to_owned())?;

        WallpaperSurface::set(Some(wallpaper.path.clone()));
        drop(Self::write());
        Ok(wallpaper)
    }

    pub fn next_and_apply() -> Result<Wallpaper, String> {
        if !Self::next() {
            return Err("No next wallpaper is available".into());
        }
        Self::apply()
    }

    pub fn previous_and_apply() -> Result<Wallpaper, String> {
        if !Self::previous() {
            return Err("No previous wallpaper is available".into());
        }
        Self::apply()
    }

    pub fn random_and_apply() -> Result<Wallpaper, String> {
        if !Self::random() {
            return Err("No wallpapers are available".into());
        }
        Self::apply()
    }

    pub fn reload() -> Result<(), String> {
        Self::load(None).map_err(|error| error.to_string())
    }

    pub fn clear_selection() {
        if let Some(backend) = Self::backend() {
            let _ = backend.clear_selection();
        }
        drop(Self::write());
    }

    /// Load one page of wallpaper metadata from the repository.
    pub fn load_page(page: usize) -> bool {
        let loaded = Self::backend()
            .is_some_and(|backend| backend.load_page(page, PAGE_SIZE).is_ok());
        if loaded {
            drop(Self::write());
        }
        loaded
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

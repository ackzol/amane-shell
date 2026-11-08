use std::{
    env,
    path::PathBuf,
    sync::{OnceLock, RwLock},
    time::Duration,
};

use amane::{Monitor, Service};

use crate::core::{config::config::expand_path, service::ConfigService};

use crate::panels::{Panels, animation::PanelAnimationConfig};

use super::{
    scanner,
    state::{WallXState, Wallpaper, WallpaperDirection, WallpaperEvent},
};

const WALLPAPER_PANEL_ID: usize = 2;
const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

static STATE: OnceLock<RwLock<WallXState>> = OnceLock::new();

pub struct WallX;

impl WallX {
    // --------------------------------------------------
    // State
    // --------------------------------------------------

    fn state() -> &'static RwLock<WallXState> {
        STATE.get_or_init(|| RwLock::new(WallXState::default()))
    }

    // --------------------------------------------------
    // Initialization
    // --------------------------------------------------

    pub fn initialize() {
        let config = ConfigService::load();

        Panels::set_animation(
            WALLPAPER_PANEL_ID,
            PanelAnimationConfig::new(config.animation_preset(), config.animation_duration()),
        );

        if let Err(error) = Self::load(None) {
            eprintln!("WallX: {error}");
        }
    }

    // --------------------------------------------------
    // Visibility
    // --------------------------------------------------

    pub fn toggle(monitor: &Monitor, _: &[String]) -> String {
        Panels::toggle(WALLPAPER_PANEL_ID, &monitor.name);

        if Self::is_open() {
            String::from("opened")
        } else {
            String::from("closed")
        }
    }

    pub fn is_open() -> bool {
        Panels::is_open(WALLPAPER_PANEL_ID)
    }

    pub fn is_shown(monitor: &Monitor) -> bool {
        Panels::shown(WALLPAPER_PANEL_ID, monitor)
    }

    pub fn close(monitor: &Monitor) {
        if Self::is_shown(monitor) {
            Panels::toggle(WALLPAPER_PANEL_ID, &monitor.name);
        }
    }

    // --------------------------------------------------
    // Wallpaper Loading
    // --------------------------------------------------

    pub fn load(directory: Option<PathBuf>) -> std::io::Result<()> {
        let config = ConfigService::load();

        let directory = directory
            .filter(|path| path.is_dir())
            .or_else(|| {
                env::var_os("Wallpaper")
                    .map(PathBuf::from)
                    .filter(|path| path.is_dir())
            })
            .or_else(|| {
                let path = expand_path(&config.wallpaper.folder);
                path.is_dir().then_some(path)
            })
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "Wallpaper directory does not exist",
                )
            })?;

        let wallpapers = scanner::scan(&directory)?;

        let mut state = Self::state()
            .write()
            .map_err(|e| std::io::Error::other(e.to_string()))?;

        state.wallpapers = wallpapers;
        state.selected = (!state.wallpapers.is_empty()).then_some(0);

        Ok(())
    }

    // --------------------------------------------------
    // Wallpaper Navigation
    // --------------------------------------------------

    pub fn dispatch(event: WallpaperEvent) {
        Self::state().write().unwrap().handle(event);
    }

    pub fn set_direction(direction: WallpaperDirection) {
        Self::state().write().unwrap().direction = direction;
    }

    pub fn selected() -> Option<Wallpaper> {
        let state = Self::state().read().unwrap();

        state
            .selected
            .and_then(|index| state.wallpapers.get(index))
            .cloned()
    }

    pub fn wallpapers() -> Vec<Wallpaper> {
        Self::state().read().unwrap().wallpapers.clone()
    }

    pub fn ipc(args: &[String]) -> String {
        match args.first().map(String::as_str) {
            Some("toggle") => {
                let Some(monitor) = args.get(1) else {
                    return "Usage: WallX toggle <monitor>".into();
                };

                Panels::toggle(WALLPAPER_PANEL_ID, monitor);

                "WallX toggled.".into()
            }

            Some("open") => {
                let Some(monitor) = args.get(1) else {
                    return "Usage: WallX open <monitor>".into();
                };

                Panels::show(WALLPAPER_PANEL_ID, monitor);

                "WallX opened.".into()
            }

            Some("close") => {
                Panels::close(WALLPAPER_PANEL_ID);

                "WallX closed.".into()
            }

            Some("next") => {
                Self::dispatch(WallpaperEvent::Next);
                "Wallpaper changed.".into()
            }

            Some("previous") => {
                Self::dispatch(WallpaperEvent::Previous);
                "Wallpaper changed.".into()
            }

            Some("random") => {
                Self::dispatch(WallpaperEvent::Random);
                "Random wallpaper selected.".into()
            }

            Some("reload") => match Self::load(None) {
                Ok(()) => "Wallpapers reloaded.".into(),
                Err(error) => format!("Failed to reload wallpapers: {error}"),
            },

            Some("status") => {
                if Self::is_open() {
                    "WallX is open.".into()
                } else {
                    "WallX is closed.".into()
                }
            }

            _ => String::from(
                "Usage: WallX <toggle|open|close|next|previous|random|reload|status>",
            ),
        }
    }
}


// --------------------------------------------------
// Service
// --------------------------------------------------

impl Service for WallX {
    fn new() -> Self {
        Self
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

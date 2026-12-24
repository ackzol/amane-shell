use super::service::WallX;
use amane::Monitor;
use amane_panels::Panels;
use amane_wallx::state::Wallpaper;

const WALLPAPER_PANEL_ID: usize = 2;

impl WallX {
    pub fn toggle(monitor: &Monitor, _: &[String]) -> String {
        Panels::toggle(WALLPAPER_PANEL_ID, &monitor.name);
        if Self::is_shown(monitor) {
            "opened".into()
        } else {
            "closed".into()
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
                if Self::next() {
                    "Next wallpaper selected.".into()
                } else {
                    "No wallpapers available.".into()
                }
            }
            Some("previous") => {
                if Self::previous() {
                    "Previous wallpaper selected.".into()
                } else {
                    "No wallpapers available.".into()
                }
            }
            Some("random") => {
                if Self::random() {
                    "Random wallpaper selected.".into()
                } else {
                    "No wallpapers available.".into()
                }
            }
            Some("select") => {
                let Some(index) = args.get(1).and_then(|v| v.parse::<usize>().ok()) else {
                    return "Usage: WallX select <index>".into();
                };
                if Self::select_index(index) {
                    format!("Wallpaper {index} selected.")
                } else {
                    "Invalid wallpaper index.".into()
                }
            }
            Some("apply") => match Self::apply() {
                Ok(wallpaper) => format!("Wallpaper selected for application: {}", wallpaper.name),
                Err(error) => format!("Failed to apply wallpaper: {error}"),
            },
            Some("reload") => match Self::reload() {
                Ok(()) => "Wallpapers reloaded.".into(),
                Err(error) => format!("Failed to reload wallpapers: {error}"),
            },
            Some("status") => format!(
                "WallX: {}\nTotal wallpapers: {}\nSelected: {}",
                if Self::is_open() { "Open" } else { "Closed" },
                Self::total(),
                Self::selected()
                    .map(|w| w.name)
                    .unwrap_or_else(|| "None".into()),
            ),
            _ => "Usage: WallX <toggle|open|close|next|previous|random|select|apply|reload|status>"
                .into(),
        }
    }
}

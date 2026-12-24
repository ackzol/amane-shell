use amane::Monitor;
use amane_panels::Panels;

use super::service::WallX;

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
                    return "Usage: amane ipc call WallX toggle <monitor>".into();
                };
                Panels::toggle(WALLPAPER_PANEL_ID, monitor);
                "WallX toggled.".into()
            }
            Some("open") => {
                let Some(monitor) = args.get(1) else {
                    return "Usage: amane ipc call WallX open <monitor>".into();
                };
                Panels::show(WALLPAPER_PANEL_ID, monitor);
                "WallX opened.".into()
            }
            Some("close") => {
                Panels::close(WALLPAPER_PANEL_ID);
                "WallX closed.".into()
            }
            Some("next") => match Self::next_and_apply() {
                Ok(wallpaper) => format!("Applied next wallpaper: {}", wallpaper.name),
                Err(error) => format!("Unable to apply next wallpaper: {error}"),
            },
            Some("previous") => match Self::previous_and_apply() {
                Ok(wallpaper) => format!("Applied previous wallpaper: {}", wallpaper.name),
                Err(error) => format!("Unable to apply previous wallpaper: {error}"),
            },
            Some("random") => match Self::random_and_apply() {
                Ok(wallpaper) => format!("Applied random wallpaper: {}", wallpaper.name),
                Err(error) => format!("Unable to apply random wallpaper: {error}"),
            },
            Some("select") => {
                let Some(id) = args.get(1) else {
                    return "Usage: amane ipc call WallX select <wallpaper-id>".into();
                };
                match Self::select_and_apply(id) {
                    Ok(wallpaper) => format!("Applied wallpaper: {}", wallpaper.name),
                    Err(error) => format!("Unable to apply wallpaper: {error}"),
                }
            }
            Some("apply") => match Self::apply() {
                Ok(wallpaper) => format!("Applied wallpaper: {}", wallpaper.name),
                Err(error) => format!("Unable to apply wallpaper: {error}"),
            },
            Some("reload") => match Self::reload() {
                Ok(()) => "Wallpaper library reloaded.".into(),
                Err(error) => format!("Unable to reload wallpaper library: {error}"),
            },
            Some("status") => {
                let selected = Self::selected()
                    .map(|wallpaper| wallpaper.name)
                    .unwrap_or_else(|| "None".into());
                let current = Self::current()
                    .map(|wallpaper| wallpaper.name)
                    .unwrap_or_else(|| "None".into());

                format!(
                    "WallX: {}\nTotal wallpapers: {}\nSelected: {}\nApplied: {}",
                    if Self::is_open() { "Open" } else { "Closed" },
                    Self::total(),
                    selected,
                    current,
                )
            }
            _ => "Usage: WallX <toggle|open|close|next|previous|random|select|apply|reload|status>".into(),
        }
    }
}

use super::state::WallX;

use amane_panels::Panels;

impl WallX {
    /// Static callback expected by AmaneApp::ipc().
    pub fn ipc_callback(args: &[String]) -> String {
        Self::instance().ipc(args)
    }

    /// Handle WallX IPC commands.
    pub fn ipc(&self, args: &[String]) -> String {
        match args.first().map(String::as_str) {
            Some("toggle") => {
                let Some(monitor) = args.get(1) else {
                    return "Usage: amane ipc call WallX toggle <monitor>".into();
                };
                Panels::toggle(self.id.as_str(), monitor);
                "WallX toggled.".into()
            }

            Some("close") => {
                self.close();
                "WallX closed.".into()
            }

            Some("next") => match Self::next_and_apply() {
                Ok(wallpaper) => {
                    format!("Applied next wallpaper: {}", wallpaper.name)
                }
                Err(error) => {
                    format!("Unable to apply next wallpaper: {error}")
                }
            },

            Some("previous") => match Self::previous_and_apply() {
                Ok(wallpaper) => {
                    format!("Applied previous wallpaper: {}", wallpaper.name)
                }
                Err(error) => {
                    format!("Unable to apply previous wallpaper: {error}")
                }
            },

            Some("random") => match Self::random_and_apply() {
                Ok(wallpaper) => {
                    format!("Applied random wallpaper: {}", wallpaper.name)
                }
                Err(error) => {
                    format!("Unable to apply random wallpaper: {error}")
                }
            },

            Some("select") => {
                let Some(id) = args.get(1) else {
                    return "Usage: WallX select <wallpaper-id>".into();
                };

                match Self::select_and_apply(id) {
                    Ok(wallpaper) => {
                        format!("Applied wallpaper: {}", wallpaper.name)
                    }
                    Err(error) => {
                        format!("Unable to apply wallpaper: {error}")
                    }
                }
            }

            Some("apply") => match Self::apply() {
                Ok(wallpaper) => {
                    format!("Applied wallpaper: {}", wallpaper.name)
                }
                Err(error) => {
                    format!("Unable to apply wallpaper: {error}")
                }
            },

            Some("reload") => match Self::reload() {
                Ok(()) => "Wallpaper library reloaded.".into(),
                Err(error) => {
                    format!("Unable to reload wallpaper library: {error}")
                }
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
                    if self.is_open() { "Open" } else { "Closed" },
                    Self::total(),
                    selected,
                    current,
                )
            }

            _ => "Usage: WallX <close|next|previous|random|select|apply|reload|status>".into(),
        }
    }
}

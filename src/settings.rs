pub struct Settings;

pub struct Config {
    pub panel_visibility: String,
    pub panel_opacity: f64,
}

pub static ICON_FOLDER: &str = "/home/soloz35/.config/amane/icon/";

impl Settings {
    pub fn read() -> Self {
        Self
    }

    pub fn config(&self, key: &str) -> &str {
        match key {
            "panel_visibility" => "hidden",
            _ => "",
        }
    }
}

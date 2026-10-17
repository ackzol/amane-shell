// src/components/bar/about.rs
use super::left::*;
use crate::service::system;
use crate::theme::colour::ThemeMode;
use amane::{Center, Color, Padding, Rectangle, Text};
pub struct About;

impl About {
    pub fn new() -> Self {
        Self
    }

    pub fn view(&self) -> Rectangle {
        let theme = ThemeMode::new();
        Rectangle::new()
            .width(ABOUT_SIZE.0)
            .height(ABOUT_SIZE.1)
            .fill(theme.colours.background.as_str())
            .radius(48.0)
            .padding(Padding {
                top: 0.0,
                right: 6.0,
                bottom: 0.0,
                left: 0.0,
            })
            .align_child(Center, Center)
            .child(
                Text::new(format!("{}", system::System::new().distro_icon()))
                    .size(18.0)
                    .font("Symbols Nerd Font")
                    .color(Color::WHITE),
            )
    }
}

impl Default for About {
    fn default() -> Self {
        Self::new()
    }
}

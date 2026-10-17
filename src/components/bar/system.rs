use super::left::SYSTEM_SIZE;
use crate::theme::colour::ThemeMode;

use amane::{Center, Color, Monitor, Pointer, Rectangle, Service, Text};
use std::time::Duration;

pub struct System {
    pub panel: bool,
}

impl Service for System {
    fn new() -> Self {
        Self { panel: false }
    }

    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl System {
    pub const fn new() -> Self {
        Self { panel: false }
    }

    /// Toggle Quick Settings visibility.
    pub fn toggle() {
        let mut state = Self::write();
        state.panel = !state.panel;
    }

    /// Return the current visibility state.
    pub fn is_open() -> bool {
        Self::read().panel
    }

    /// Build the System button.
    pub fn view(&self, _monitor: &Monitor) -> Rectangle {
        let theme = ThemeMode::new();

        Rectangle::new()
            .width(SYSTEM_SIZE.0)
            .height(SYSTEM_SIZE.1)
            .fill(theme.colours.surface.as_str())
            .radius(24.0)
            .padding(8.0)
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(|_| {
                Self::toggle();
            })
            .child(Text::new("i").color(Color::WHITE))
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}
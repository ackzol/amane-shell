
use std::time::Duration;

use amane::Size::Parent;
use amane::{Center, Color, Monitor, Pointer, Rectangle, Service, Text};

use crate::panels::quick_settings;
use crate::theme::colour::ThemeMode;

/// Reactive state for the Quick Settings layer window.
pub struct QuickSettingsState {
    pub open: bool,
}

impl Service for QuickSettingsState {
    fn new() -> Self {
        Self { open: false }
    }

    // This state changes only when the user clicks the panel button.
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

pub fn view() -> Rectangle {
    let theme = ThemeMode::new();

    Rectangle::new()
        .width(35.0)
        .height(35.0)
        .fill(theme.colours.surface.as_str())
        .radius(24.0)
        .padding(8.0)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(|_| {
            let mut state = QuickSettingsState::write();
            state.open = !state.open;
        })
        .child(Text::new("i").color(Color::WHITE))
}

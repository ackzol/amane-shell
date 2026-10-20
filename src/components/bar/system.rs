// src/components/bar/system.rs

use super::left::{LeftSection, LeftWidget, SYSTEM_SIZE};

use crate::overlay::Region;
use crate::panels::Panel;
use crate::theme::colour::ThemeMode;

use amane::{
    Center, Color, Column, LayerWindow, Monitor, Pointer, Rectangle, Service, Text, Widget,
};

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

    /// Toggle the system panel.
    pub fn toggle(monitor: &Monitor) {
        let is_open = {
            let mut state = Self::write();
            state.panel = !state.panel;
            state.panel
        };

        println!("System panel open: {is_open}");

        // Calculate the panel anchor from its position in the bar.
        let anchor = Self::new().region();

        Panel::new()
           .id("system-panel")
           .with_size(360.0, 420.0)
           .with_anchor(Region::new(202.0, 12.5, 35.0, 35.0))
           .visible(true);
            .with_widgets(|| {
                    let widgets: Vec<Box<dyn Widget>> = vec![
                        Box::new(
                            Rectangle::new()
                                .width(100.0)
                                .height(40.0)
                        ),
                    ];
            
                    widgets
                });
            

        // Important:
        // The returned LayerWindow must be registered with your application
        // or updated through your existing window-management mechanism.
        // Creating it here alone may not display a new window.
    }

    pub fn is_open() -> bool {
        Self::read().panel
    }

    /// The system icon shown in the bar.
    pub fn view(&self, monitor: &Monitor) -> Rectangle {
        let theme = ThemeMode::new();
        let monitor = monitor.clone();

        Rectangle::new()
            .width(SYSTEM_SIZE.0)
            .height(SYSTEM_SIZE.1)
            .fill(theme.colours.surface.as_str())
            .radius(24.0)
            .padding(8.0)
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(move |_| Self::toggle(&monitor))
            .child(Text::new("i").color(Color::WHITE))
    }

    /// Position of the panel relative to the system icon.
    fn region(&self) -> Region {
        LeftSection::new().position(
            crate::bar::Bar::new().region(),
            LeftWidget::System,
        )
    }

    /// Panel contents.
    pub fn layer(&self) -> impl Widget + 'static {
        Column::new(vec![
            Box::new(Text::new("System Settings")),
        ])
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}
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

    pub fn toggle(monitor: &Monitor) {
        let is_open = {
            let mut state = Self::write();
            state.panel = !state.panel;
            state.panel
        }; // Release the write guard here.
    
        println!("System panel open: {is_open}");
    
        Panel::default()
            .visible(is_open)
            .layer(Self::new().region(), Self::new().layer())
            .view(monitor);
    }
    
    pub fn is_open() -> bool {
        Self::read().panel
    }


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

    fn region(&self) -> Region {
        LeftSection::new().position(crate::bar::Bar::new().region(), LeftWidget::System)
    }

    /// Return the panel content as a widget.
    pub fn layer(&self) -> impl Widget + 'static {
        Column::new(vec![Box::new(Text::new("System Settings"))])
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}

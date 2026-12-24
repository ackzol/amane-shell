// src/components/bar/about.rs

use super::{ABOUT_SIZE, LeftSection, LeftWidget};

use crate::core::service::system;
use crate::theme::colour::ThemeMode;

use amane_panels::{
    Panels,
    animation::{AnimationFrame, PanelAnimationConfig},
    overlay::{Region, RegionMargin},
};

use amane::{
    Center, Color, Column, LayerWindow, Monitor, Pointer, Rectangle, Service, Text, Widget,
};

use std::time::Duration;

pub struct About {
    pub panel: bool,
}

impl Service for About {
    fn new() -> Self {
        Self { panel: false }
    }

    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl About {
    pub const fn new() -> Self {
        Self { panel: false }
    }

    /// Toggle the About panel.
    pub fn toggle(monitor: &Monitor) {
        let is_open = {
            let mut state = Self::write();
            state.panel = !state.panel;
            state.panel
        };

        println!("About panel open: {is_open}");

        let anchor = Self::new().region();

        /*  let _window = Panel::new()
           .with_size(370.0, 450.0)
           .with_anchor(anchor)
           .with_visible(is_open)
           .add_layer(Self::new().layer())
           .view(monitor);
        */

        // Register or update the returned LayerWindow through
        // your application's existing window-management mechanism.
    }

    /// Whether the About panel is open.
    pub fn is_open() -> bool {
        Self::read().panel
    }

    /// About icon displayed in the bar.
    pub fn view(&self, monitor: &Monitor) -> Rectangle {
        let theme = ThemeMode::new();
        let monitor = monitor.clone();

        Rectangle::new()
            .width(ABOUT_SIZE.0)
            .height(ABOUT_SIZE.1)
            .fill(theme.colours.background.as_str())
            .radius(48.0)
            .padding(6.0)
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(move |_| Self::toggle(&monitor))
            .child(
                Text::new(format!("{}", system::System::new().distro_icon()))
                    .size(18.0)
                    .font("Symbols Nerd Font")
                    .color(Color::WHITE),
            )
    }

    /// Position of the About panel relative to its bar icon.
    fn region(&self) -> Region {
        LeftSection::new().position(crate::bar::Bar::new().region(), LeftWidget::System)
    }

    /// Contents of the About panel.
    pub fn layer(&self) -> impl Widget + 'static {
        Column::new(vec![
            Box::new(Text::new("About")),
            Box::new(Text::new("Teaklkdhiug")),
        ])
    }
}

impl Default for About {
    fn default() -> Self {
        Self::new()
    }
}

use super::left::{LeftSection, LeftWidget, SYSTEM_SIZE};

use crate::{
    bar::Bar,
    overlay::{Region, RegionMargin},
    panels::Panels,
    theme::colour::ThemeMode,
};

use amane::{
    Center, Color, Column, LayerWindow, Monitor, Pointer, Rectangle, Service, Size::Parent, Text,
    Widget,
};

use std::time::Duration;

const SYSTEM_PANEL_ID: usize = 1;
const PANEL_SIZE: (f32, f32) = (320.0, 240.0);
const PANEL_NAMESPACE: &str = "amane-system-panel";
const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

pub struct System;

impl Service for System {
    fn new() -> Self {
        Self
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

impl System {
    pub const fn new() -> Self {
        Self
    }

    /// Toggles the system panel on the specified monitor.
    pub fn toggle(monitor: &Monitor) {
        Panels::toggle(SYSTEM_PANEL_ID, &monitor.name);
    }

    /// Returns whether the system panel is open.
    pub fn is_open() -> bool {
        Panels::is_open(SYSTEM_PANEL_ID)
    }

    /// Returns whether the system panel is shown on this monitor.
    pub fn is_shown(monitor: &Monitor) -> bool {
        Panels::shown(SYSTEM_PANEL_ID, monitor)
    }

    /// Builds the system icon displayed in the bar.
    ///
    /// This only draws the chip. The panel itself is its own window,
    /// registered in `main.rs` with `.window_per_monitor(System::window)`.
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

    /// Returns the system icon's position within the bar.
    fn region() -> Region {
        LeftSection::new().position(Bar::new().region(), LeftWidget::System)
    }

    /// The window to register per monitor: the real panel when it is open
    /// on this monitor, a 1x1 hidden window otherwise.
    pub fn window(monitor: &Monitor) -> LayerWindow {
        Self::panel_window(monitor).unwrap_or_else(|| Panels::hidden(PANEL_NAMESPACE))
    }

    pub fn glass_values(light_theme: bool) -> Vec<[f32; 4]> {
        vec![[
            24.0, // Corner radius
            2.0,  // Border width
            0.85, // Glow strength
            if light_theme { 1.0 } else { 0.0 },
        ]]
    }

    /// Builds the system panel window, or None when it is not open on this monitor.
    pub fn panel_window(monitor: &Monitor) -> Option<LayerWindow> {
        // Colours faded by the panel's fade-in animation (see `Panels::look`).
        let colours = Panels::look(SYSTEM_PANEL_ID, monitor)?;
        let values: Vec<[f32; 4]> = vec![
            [0.05, 0.10, 0.35, 1.0], // Color 1
            [0.15, 0.65, 0.95, 1.0], // Color 2
            [5.0, 3.0, 0.6, 0.2],    // Wave parameters
            [0.2, 0.0, 0.0, 0.0],    // Gradient offset
        ];
        Some(
            Panels::window(
                Self::region(),
                PANEL_SIZE,
                PANEL_NAMESPACE,
                monitor,
                RegionMargin {
                    top: 10.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: 0.0,
                },
            )
            .child(
                Rectangle::new()
                    .width(Parent)
                    .height(Parent)
                    .padding(16.0)
                    .shader("/home/soloz35/.config/amane/src/theme/shader/glass.wgsl")
                    .shader_values(vec![
                        [0.075, 0.085, 0.105, 0.76], // 0: Dark tint RGB + opacity
                        [0.20, 0.23, 0.28, 0.65],    // 1: Fresnel colour + strength
                        [0.75, 0.82, 0.95, 0.075],   // 2: Reflection colour + strength
                        [0.85, 0.90, 1.00, 0.11],    // 3: Highlight colour + strength
                        [0.48, 0.56, 0.70, 0.12],    // 4: Edge colour + strength
                        [0.055, 0.018, 0.0, 0.0],    // 5: Corner radius + edge width
                        [1.4, 0.35, 0.12, 8.0],      // 6: Reflection animation
                    ])
                    .child(Text::new("System Settings").color(Color::WHITE)),
            ),
        )
    }

    /// Builds the system panel contents.
    pub fn layer(&self) -> impl Widget + 'static {
        Column::new(vec![Box::new(Text::new("System Settings"))])
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}

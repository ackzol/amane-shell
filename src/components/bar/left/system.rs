use std::time::Duration;

use amane::{
    Center, Color, Column, LayerWindow, Monitor, Parent, Pointer, Rectangle, Service, Text, Widget,
};

use super::{LeftSection, LeftWidget, SYSTEM_SIZE};

use crate::bar::Bar;

use amane_theme::ThemeMode;

use amane_panels::{
    Panels,
    animation::{AnimationFrame, PanelAnimationConfig},
    overlay::{Region, RegionMargin},
};

use amane_service::config::{Config, ConfigService, PanelTheme, expand_path};
const SYSTEM_PANEL_ID: usize = 1;
const PANEL_SIZE: (f32, f32) = (320.0, 240.0);
const PANEL_NAMESPACE: &str = "amane-system-panel";

const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

pub struct System;

impl System {
    // --------------------------------------------------
    // Initialization
    // --------------------------------------------------

    pub fn new() -> Self {
        Self
    }

    pub fn initialize() {
        let config: Config = ConfigService::load();

        let preset = config.animation_preset();
        let duration = config.animation_duration();

        Panels::set_animation(SYSTEM_PANEL_ID, PanelAnimationConfig::new(preset, duration));
    }

    // --------------------------------------------------
    // Panel State
    // --------------------------------------------------

    pub fn toggle(monitor: &Monitor) {
        Panels::toggle(SYSTEM_PANEL_ID, &monitor.name);
    }

    pub fn is_open() -> bool {
        Panels::is_open(SYSTEM_PANEL_ID)
    }

    pub fn is_shown(monitor: &Monitor) -> bool {
        Panels::shown(SYSTEM_PANEL_ID, monitor)
    }

    pub fn animation_frame() -> AnimationFrame {
        Panels::motion_frame(SYSTEM_PANEL_ID).unwrap_or_default()
    }

    // --------------------------------------------------
    // Trigger Widget
    // --------------------------------------------------

    pub fn view(&self, monitor: &Monitor) -> Rectangle {
        let monitor = monitor.clone();
        let config = ConfigService::load();
        let theme = ThemeMode::new();

        Rectangle::new()
            .width(SYSTEM_SIZE.0)
            .height(SYSTEM_SIZE.1)
            .fill(theme.colours.surface.as_str())
            .radius(config.appearance.round)
            .padding(8.0)
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(move |_| Self::toggle(&monitor))
            .child(Text::new("i").color(Color::WHITE))
    }

    // --------------------------------------------------
    // Panel Position
    // --------------------------------------------------

    fn region() -> Region {
        LeftSection::new().position(Bar::new().region(), LeftWidget::System)
    }

    // --------------------------------------------------
    // Panel Window
    // --------------------------------------------------

    pub fn window(monitor: &Monitor) -> LayerWindow {
        Self::panel_window(monitor).unwrap_or_else(|| Panels::hidden(PANEL_NAMESPACE))
    }

    pub fn panel_window(monitor: &Monitor) -> Option<LayerWindow> {
        if !Self::is_shown(monitor) {
            return None;
        }

        let config: Config = ConfigService::load();

        let preset = config.animation_preset();
        let duration = config.animation_duration();

        Panels::set_animation(SYSTEM_PANEL_ID, PanelAnimationConfig::new(preset, duration));

        let frame = Self::animation_frame();

        let mut panel = Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(16.0)
            .radius(config.appearance.round)
            .opacity(frame.opacity)
            .rotate(frame.rotate_z)
            .scale((frame.scale_x + frame.scale_y) * 0.5)
            .translate(frame.translate_x, frame.translate_y);

        match config.resolve_panel_theme() {
            PanelTheme::Shader { path, values } => {
                panel = panel.shader(&path).shader_values(values);
            }

            PanelTheme::Solid { colour } => {
                panel = panel.fill(colour.as_str());
            }
        }

        panel = panel.child(Text::new("System Settings").color(Color::WHITE));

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
                frame,
            )
            .child(panel),
        )
    }

    // --------------------------------------------------
    // Layer
    // --------------------------------------------------

    pub fn layer(&self) -> impl Widget + 'static {
        Column::new(vec![Box::new(Text::new("System Settings"))])
    }
}

// --------------------------------------------------
// Service
// --------------------------------------------------

impl Service for System {
    fn new() -> Self {
        Self::new()
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}

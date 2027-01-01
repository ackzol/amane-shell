use amane::{Center, Color, Column, Layer, LayerWindow, Monitor, Parent, Rectangle, Text};

use crate::{
    core::{Config, PanelTheme, service::ConfigService},
    panels::{Panels, animation::AnimationFrame},
};

use super::service::WallX;

const WALLPAPER_PANEL_ID: usize = 2;
const WALLPAPER_SIZE: (f32, f32) = (500.0, 380.0);
const WALLPAPER_NAMESPACE: &str = "amane-wallpaper-launcher";

impl WallX {
    // --------------------------------------------------
    // Animation
    // --------------------------------------------------

    pub fn animation_frame() -> AnimationFrame {
        Panels::motion_frame(WALLPAPER_PANEL_ID).unwrap_or_default()
    }

    // --------------------------------------------------
    // Window
    // --------------------------------------------------

    pub fn window(monitor: &Monitor) -> LayerWindow {
        Self::panel_window(monitor).unwrap_or_else(|| Panels::hidden(WALLPAPER_NAMESPACE))
    }

    pub fn panel_window(monitor: &Monitor) -> Option<LayerWindow> {
        // Always hidden until explicitly toggled.
        if !Self::is_shown(monitor) {
            return None;
        }

        let config: Config = ConfigService::load();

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

        // --------------------------------------------------
        // Theme
        // --------------------------------------------------

        match config.resolve_panel_theme() {
            PanelTheme::Shader { path, values } => {
                panel = panel.shader(&path).shader_values(values);
            }

            PanelTheme::Solid { colour } => {
                panel = panel.fill(colour.as_str());
            }
        }

        // --------------------------------------------------
        // Content
        // --------------------------------------------------

        let wallpapers = Self::wallpapers();

        let title = Text::new("Wallpaper Launcher").color(Color::WHITE);

        let subtitle =
            Text::new(format!("{} wallpapers available", wallpapers.len())).color(Color::WHITE);

        panel = panel.child(Column::new(vec![Box::new(title), Box::new(subtitle)]).gap(8.0));

        // --------------------------------------------------
        // Centered Layer Window
        // --------------------------------------------------

        Some(
            LayerWindow::new()
                .width(WALLPAPER_SIZE.0)
                .height(WALLPAPER_SIZE.1)
                .layer(Layer::Overlay)
                .namespace(WALLPAPER_NAMESPACE)
                .child(panel),
        )
    }
}

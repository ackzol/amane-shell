use amane::{Color, Column, Image, Layer, LayerWindow, Monitor, Parent, Rectangle, Text, Widget};
use std::path::Path;
use crate::{
    core::{Config, PanelTheme, WallpaperLayout, service::ConfigService},
    panels::{Panels, animation::AnimationFrame},
};

use super::{service::WallX, state::Wallpaper};

// ============================================================
// Constants
// ============================================================

const WALLPAPER_PANEL_ID: usize = 2;

const WALLPAPER_SIZE: (f32, f32) = (1080.0, 960.0);

const WALLPAPER_NAMESPACE: &str = "amane-wallpaper-launcher";

const PANEL_PADDING: f32 = 20.0;
const PANEL_GAP: f32 = 20.0;

const THUMBNAIL_SIZE: f32 = 200.0;
const THUMBNAIL_IMAGE_HEIGHT: f32 = THUMBNAIL_SIZE * 0.8;

// ============================================================
// WallX Window
// ============================================================

impl WallX {
    // --------------------------------------------------------
    // Animation
    // --------------------------------------------------------

    pub fn animation_frame() -> AnimationFrame {
        Panels::motion_frame(WALLPAPER_PANEL_ID).unwrap_or_default()
    }

    // --------------------------------------------------------
    // Window Entry
    // --------------------------------------------------------

    pub fn window(monitor: &Monitor) -> LayerWindow {
        Self::panel_window(monitor).unwrap_or_else(|| Panels::hidden(WALLPAPER_NAMESPACE))
    }

    // --------------------------------------------------------
    // Panel Window
    // --------------------------------------------------------

    pub fn panel_window(monitor: &Monitor) -> Option<LayerWindow> {
        if !Self::is_shown(monitor) {
            return None;
        }

        let config = ConfigService::load();
        let frame = Self::animation_frame();

        let panel = Self::build_panel(&config, frame);

        Some(
            LayerWindow::new()
                .width(WALLPAPER_SIZE.0)
                .height(WALLPAPER_SIZE.1)
                .layer(Layer::Overlay)
                .namespace(WALLPAPER_NAMESPACE)
                .child(panel),
        )
    }

    // --------------------------------------------------------
    // Panel Construction
    // --------------------------------------------------------

    fn build_panel(config: &Config, frame: AnimationFrame) -> Rectangle {
        let panel = Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(PANEL_PADDING)
            .radius(config.appearance.round)
            .opacity(frame.opacity)
            .rotate(frame.rotate_z)
            .scale((frame.scale_x + frame.scale_y) * 0.5)
            .translate(frame.translate_x, frame.translate_y);

        let panel = Self::apply_theme(panel, config);

        let content = Column::new(vec![
            Box::new(Self::header()),
            Box::new(Self::content(config)),
        ])
        .gap(PANEL_GAP);

        panel.child(content)
    }

    // --------------------------------------------------------
    // Theme
    // --------------------------------------------------------

    fn apply_theme(panel: Rectangle, config: &Config) -> Rectangle {
        match config.resolve_panel_theme() {
            PanelTheme::Shader { path, values } => panel.shader(&path).shader_values(values),

            PanelTheme::Solid { colour } => panel.fill(colour.as_str()),
        }
    }

    // --------------------------------------------------------
    // Header
    // --------------------------------------------------------

    fn header() -> Column {
        let wallpapers = Self::wallpapers();

        let title = Text::new("Wallpaper Launcher").color(Color::WHITE);

        let subtitle =
            Text::new(format!("{} wallpapers available", wallpapers.len(),)).color(Color::WHITE);

        Column::new(vec![Box::new(title), Box::new(subtitle)]).gap(8.0)
    }

    // --------------------------------------------------------
    // Wallpaper Content
    // --------------------------------------------------------

    fn content(config: &Config) -> Column {
        let wallpapers = Self::wallpapers();

        let layout = Self::layout_name(config.wallpaper.layout);

        let heading = Text::new(format!("{layout} Layout")).color(Color::WHITE);

        let description =
            Text::new(format!("Displaying {} wallpapers", wallpapers.len(),)).color(Color::WHITE);

        let mut children: Vec<Box<dyn Widget>> = Vec::new();
        
        children.push(Box::new(heading));
        children.push(Box::new(description));
        
        for wallpaper in &wallpapers {
            children.push(Box::new(Self::wallpaper_card(wallpaper)));
        }

        Column::new(children).gap(12.0)
    }

    // --------------------------------------------------------
    // Wallpaper Card
    // --------------------------------------------------------

    fn wallpaper_card(wallpaper: &Wallpaper) -> Column {
        let thumbnail = Rectangle::new()
            .width(THUMBNAIL_SIZE)
            .height(THUMBNAIL_IMAGE_HEIGHT)
            .radius(10.0)
            .fill(
                Image::cover(wallpaper.path.clone())
                    .thumbnail(THUMBNAIL_SIZE as u32, THUMBNAIL_IMAGE_HEIGHT as u32),
            );

        let name = Text::new(wallpaper.name.clone()).color(Color::WHITE);

        Column::new(vec![Box::new(thumbnail), Box::new(name)]).gap(6.0)
    }

    // --------------------------------------------------------
    // Layout Selection
    // --------------------------------------------------------

    fn layout_name(layout: WallpaperLayout) -> &'static str {
        match layout {
            WallpaperLayout::Grid => "Grid",
            WallpaperLayout::Horizontal => "Horizontal",
            WallpaperLayout::Vertical => "Vertical",
            WallpaperLayout::Collage => "Collage",
            WallpaperLayout::SideAngle => "Side Angle",
        }
    }
}

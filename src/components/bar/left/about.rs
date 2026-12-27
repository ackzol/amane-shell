use std::{sync::OnceLock, time::Duration};

use amane::{
    Center, Color, Column, LayerWindow, Monitor, Parent, Pointer, Rectangle, Service, Text, Widget,
};

use amane_core::logging::{debug, info};

use amane_panels::{
    Panels,
    motion::{AnimationFrame, PanelAnimationConfig},
    overlay::{Region, RegionMargin},
};

use amane_service::config::{Config, ConfigService, PanelTheme};
use amane_theme::ThemeMode;

use super::{ABOUT_SIZE, LeftSection, LeftWidget};
use crate::bar::Bar;

// --------------------------------------------------
// Constants
// --------------------------------------------------

const PANEL_NAMESPACE: &str = "amane-about-panel";

const PANEL_WIDTH: f32 = 20.0;
const PANEL_HEIGHT: f32 = 30.0;

const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

// --------------------------------------------------
// Instance
// --------------------------------------------------

static INSTANCE: OnceLock<About> = OnceLock::new();
static PANEL_ID: OnceLock<String> = OnceLock::new();

/// Amane About panel.
pub struct About {
    id: String,
}

impl About {
    // --------------------------------------------------
    // Lifecycle
    // --------------------------------------------------

    /// Creates an About panel with a stable runtime ID.
    pub fn new() -> Self {
        let id = PANEL_ID.get_or_init(Panels::GenerateId).clone();

        Self { id }
    }

    /// Registers and initializes the About panel.
    pub fn initialize() {
        let panel = Self::instance();

        Panels::register(panel.id().to_owned(), "About".to_owned());

        panel.configure();

        info!("About panel initialized (id: {})", panel.id());
    }

    /// Returns the shared About instance.
    pub fn instance() -> &'static Self {
        INSTANCE.get_or_init(Self::new)
    }

    /// Applies panel animation configuration.
    pub fn configure(&self) {
        let config: Config = ConfigService::load();

        Panels::set_animation(
            self.id(),
            PanelAnimationConfig::new(config.animation_preset(), config.animation_duration()),
        );

        info!("About panel configuration updated (id: {})", self.id());
    }

    /// Returns the stable panel ID.
    pub fn id(&self) -> &str {
        &self.id
    }

    // --------------------------------------------------
    // Application Callbacks
    // --------------------------------------------------

    pub fn window_callback(monitor: &Monitor) -> LayerWindow {
        Self::instance().window(monitor)
    }

    pub fn view_callback(monitor: &Monitor) -> Rectangle {
        Self::instance().view(monitor)
    }

    // --------------------------------------------------
    // Panel State
    // --------------------------------------------------

    pub fn toggle(&self, monitor: &Monitor) {
        debug!(
            "About panel toggle requested (id: {}, monitor: {})",
            self.id(),
            monitor.name
        );

        Panels::toggle(self.id(), monitor.name.as_str());
    }

    pub fn is_open(&self) -> bool {
        Panels::is_open(self.id())
    }

    pub fn is_shown(&self, monitor: &Monitor) -> bool {
        Panels::shown(self.id().to_owned(), monitor.name.as_str())
    }

    pub fn animation_frame(&self) -> AnimationFrame {
        Panels::motion_frame(self.id()).unwrap_or_default()
    }

    /// Calculates dimensions using monitor percentages.
    pub fn perc(width_percent: f32, height_percent: f32, monitor: &Monitor) -> (f32, f32) {
        (
            monitor.width as f32 * width_percent / 100.0,
            monitor.height as f32 * height_percent / 100.0,
        )
    }

    // --------------------------------------------------
    // Trigger
    // --------------------------------------------------

    pub fn view(&self, monitor: &Monitor) -> Rectangle {
        let monitor_name = monitor.name.clone();
        let id = self.id.clone();

        let config: Config = ConfigService::load();
        let theme = ThemeMode::new();

        Rectangle::new()
            .width(ABOUT_SIZE.0)
            .height(ABOUT_SIZE.1)
            .fill(theme.colours.surface.as_str())
            .radius(config.appearance.round)
            .padding(8.0)
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(move |_| {
                info!(
                    "About trigger clicked (id: {}, monitor: {})",
                    id, monitor_name
                );

                Panels::toggle(id.as_str(), monitor_name.as_str());
            })
            .child(Text::new("i").color(Color::WHITE))
    }

    // --------------------------------------------------
    // Panel Position
    // --------------------------------------------------

    fn region() -> Region {
        LeftSection::new().position(Bar::new().region(), LeftWidget::About)
    }

    // --------------------------------------------------
    // About Content
    // --------------------------------------------------

    /// Builds the Amane application emblem.
    fn emblem() -> Rectangle {
        Rectangle::new()
            .width(76.0)
            .height(76.0)
            .radius(20.0)
            .fill("#2563EB")
            .align_child(Center, Center)
            .child(Text::new("A").color(Color::WHITE))
    }

    /// Builds the About This Mac-style information section.
    fn content() -> impl Widget + 'static {
        Column::new(vec![
            Box::new(Self::emblem()),
            Box::new(Text::new("Amane").color(Color::WHITE)),
            Box::new(
                Text::new("A Rust-powered desktop environment").color(Color::rgb(161, 161, 170)),
            ),
            Box::new(
                Text::new("Designed for a better desktop experience.")
                    .color(Color::rgb(161, 161, 170)),
            ),
            Box::new(Text::new("APPLICATION").color(Color::rgb(96, 165, 250))),
            Box::new(Text::new("Amane Desktop").color(Color::WHITE)),
            Box::new(Text::new("Built with Rust").color(Color::rgb(161, 161, 170))),
            Box::new(Text::new("SYSTEM").color(Color::rgb(96, 165, 250))),
            Box::new(Text::new("Wayland Desktop Environment").color(Color::WHITE)),
            Box::new(Text::new("Powered by Amane").color(Color::rgb(161, 161, 170))),
        ])
    }

    // --------------------------------------------------
    // Panel Window
    // --------------------------------------------------

    /// Returns the visible About window.
    pub fn window(&self, monitor: &Monitor) -> LayerWindow {
        if !self.is_shown(monitor) {
            return Panels::hidden(PANEL_NAMESPACE);
        }

        self.panel_window(monitor)
    }

    /// Constructs the About panel.
    pub fn panel_window(&self, monitor: &Monitor) -> LayerWindow {
        let config: Config = ConfigService::load();
        let frame = self.animation_frame();

        let (width, height) = Self::perc(PANEL_WIDTH, PANEL_HEIGHT, monitor);

        let panel = Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(24.0)
            .radius(config.appearance.round)
            .opacity(frame.opacity)
            .rotate(frame.rotate_z)
            .scale((frame.scale_x + frame.scale_y) * 0.5)
            .translate(frame.translate_x, frame.translate_y);

        let panel = Self::apply_theme(panel, &config);

        let panel = panel.child(Self::content());

        Panels::window(
            Self::region(),
            (width, height),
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
        .child(panel)
    }

    // --------------------------------------------------
    // Appearance
    // --------------------------------------------------

    fn apply_theme(panel: Rectangle, config: &Config) -> Rectangle {
        match config.resolve_panel_theme() {
            PanelTheme::Shader { path, values } => panel.shader(&path).shader_values(values),

            PanelTheme::Solid { colour } => panel.fill(colour.as_str()),
        }
    }

    // --------------------------------------------------
    // Layer
    // --------------------------------------------------

    pub fn layer(&self) -> impl Widget + 'static {
        Self::content()
    }
}

// --------------------------------------------------
// Service
// --------------------------------------------------

impl Service for About {
    fn new() -> Self {
        About::new()
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

// --------------------------------------------------
// Default
// --------------------------------------------------

impl Default for About {
    fn default() -> Self {
        About::new()
    }
}

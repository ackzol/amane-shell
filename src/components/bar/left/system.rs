use std::{path::PathBuf, sync::OnceLock, time::Duration};

use amane::{
    Center, Color, Column, LayerWindow, Monitor, Parent, Pointer, Rectangle, Service, Stack, Text,
    Widget, children,
};

use amane_core::logging::info;

use amane_panels::{
    Panels,
    motion::{AnimationFrame, PanelAnimationConfig},
    overlay::{Region, RegionMargin},
};

use amane_service::config::{Config, ConfigService, ShaderSelection, ShaderThemeType, ShaderValue};

use amane_theme::{ThemeVariant, shader};

use crate::bar::Bar;

use super::{LeftSection, LeftWidget, SYSTEM_SIZE};

// ---------------------------------------------------------
// Constants
// ---------------------------------------------------------

const PANEL_NAMESPACE: &str = "amane-system-panel";

const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

const PANEL_WIDTH: f32 = 20.0;
const PANEL_HEIGHT: f32 = 30.0;

const PANEL_MARGIN: RegionMargin = RegionMargin {
    top: 10.0,
    right: 0.0,
    bottom: 0.0,
    left: 0.0,
};

// ---------------------------------------------------------
// Instance
// ---------------------------------------------------------

static INSTANCE: OnceLock<System> = OnceLock::new();
static PANEL_ID: OnceLock<String> = OnceLock::new();

/// System settings panel.
pub struct System {
    id: String,
}

impl System {
    // -----------------------------------------------------
    // Lifecycle
    // -----------------------------------------------------

    pub fn new() -> Self {
        let id = PANEL_ID.get_or_init(Panels::GenerateId).clone();

        Self { id }
    }

    pub fn initialize() {
        let system = Self::instance();

        Panels::register(system.id().to_owned(), "System".to_owned());

        system.configure();

        info!("System panel initialized (id: {})", system.id());
    }

    pub fn instance() -> &'static Self {
        INSTANCE.get_or_init(Self::new)
    }

    pub fn configure(&self) {
        let config: Config = ConfigService::load();

        Panels::set_animation(
            self.id(),
            PanelAnimationConfig::new(config.animation_preset(), config.animation_duration()),
        );

        info!("System panel configuration updated (id: {})", self.id());
    }

    pub fn id(&self) -> &str {
        self.id.as_str()
    }

    // -----------------------------------------------------
    // Application Callbacks
    // -----------------------------------------------------

    pub fn window_callback(monitor: &Monitor) -> LayerWindow {
        Self::instance().window(monitor)
    }

    pub fn view_callback(monitor: &Monitor) -> Rectangle {
        Self::instance().view(monitor)
    }

    // -----------------------------------------------------
    // Panel State
    // -----------------------------------------------------

    pub fn toggle(&self, monitor: &Monitor) {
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

    pub fn perc(width: f32, height: f32, monitor: &Monitor) -> (f32, f32) {
        (
            monitor.width as f32 * width / 100.0,
            monitor.height as f32 * height / 100.0,
        )
    }

    // -----------------------------------------------------
    // Trigger
    // -----------------------------------------------------

    pub fn view(&self, monitor: &Monitor) -> Rectangle {
        let monitor_name = monitor.name.clone();
        let id = self.id.clone();

        let config: Config = ConfigService::load();

        Rectangle::new()
            .width(SYSTEM_SIZE.0)
            .height(SYSTEM_SIZE.1)
            .fill(Color::BLACK)
            .radius(config.appearance.round)
            .padding(8.0)
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(move |_| {
                info!("System trigger clicked: id={}", id);

                Panels::toggle(id.as_str(), monitor_name.as_str());
            })
            .child(Text::new("i").color(Color::WHITE))
    }

    // -----------------------------------------------------
    // Panel Position
    // -----------------------------------------------------

    fn region() -> Region {
        LeftSection::new().position(Bar::new().region(), LeftWidget::System)
    }

    // -----------------------------------------------------
    // Background
    // -----------------------------------------------------

    /// Creates the System panel background.
    ///
    /// Uses the same shader configuration as the desktop Bar.
    fn background() -> Rectangle {
        let config: Config = ConfigService::load();
        let shader_config = config.shader;

        let background = Rectangle::new()
            .width(Parent)
            .height(Parent)
            .radius(config.appearance.round);

        if !shader_config.use_shader {
            return background.fill(Color::TRANSPARENT);
        }

        match shader_config.r#type {
            // ---------------------------------------------
            // Shader Presets
            // ---------------------------------------------
            ShaderThemeType::ShaderPreset => {
                let (shader_source, values) = match shader_config.shader {
                    ShaderSelection::Glass => (shader::glass(), shader::GLASS_VALUES.to_vec()),

                    ShaderSelection::Blur => (shader::blur(), shader::GLASS_VALUES.to_vec()),

                    ShaderSelection::Wave => (shader::wave(), shader::GLASS_VALUES.to_vec()),

                    ShaderSelection::Custom => {
                        return Self::custom_background(
                            background,
                            shader_config.path,
                            shader_config.values,
                            shader_config.opacity,
                        );
                    }
                };

                let Some(shader_path) = shader_source.into_path() else {
                    return background.fill(Color::TRANSPARENT);
                };

                // Prevent the GPU shader loader from receiving
                // a path that does not exist.
                if !shader_path.is_file() {
                    return background.fill(Color::TRANSPARENT);
                }

                background
                    .fill(Color::TRANSPARENT)
                    .shader(shader_path)
                    .shader_values(values)
                    .opacity(shader_config.opacity)
            }

            // ---------------------------------------------
            // Custom Shader
            // ---------------------------------------------
            ShaderThemeType::Shader => Self::custom_background(
                background,
                shader_config.path,
                shader_config.values,
                shader_config.opacity,
            ),

            // ---------------------------------------------
            // Wallpaper Background
            // ---------------------------------------------
            ShaderThemeType::WallPaper => background.fill(Color::TRANSPARENT),

            // ---------------------------------------------
            // Solid Background
            // ---------------------------------------------
            ShaderThemeType::Solid => background.fill(match shader_config.theme {
                ThemeVariant::Dark => Color::BLACK,
                ThemeVariant::Light => Color::WHITE,
            }),
        }
    }

    /// Creates a custom shader background.
    fn custom_background(
        background: Rectangle,
        path: Option<PathBuf>,
        values: Vec<ShaderValue>,
        opacity: f32,
    ) -> Rectangle {
        let Some(path) = path else {
            return background.fill(Color::TRANSPARENT);
        };

        // Do not pass an invalid path to the GPU shader loader.
        if !path.is_file() {
            return background.fill(Color::TRANSPARENT);
        }

        let values = values.into_iter().map(ShaderValue::into_array).collect();

        background
            .fill(Color::TRANSPARENT)
            .shader(path)
            .shader_values(values)
            .opacity(opacity)
    }

    // -----------------------------------------------------
    // Content
    // -----------------------------------------------------

    /// Builds the System settings content.
    pub fn layer(&self) -> impl Widget + 'static {
        Column::new(vec![Box::new(
            Text::new("System Settings").color(Color::WHITE),
        )])
    }

    // -----------------------------------------------------
    // Layout
    // -----------------------------------------------------

    /// Builds the complete System panel layout.
    fn layout(&self, frame: AnimationFrame) -> Stack {
        let background = Self::background();

        let content = Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(16.0)
            .opacity(frame.opacity)
            .rotate(frame.rotate_z)
            .scale((frame.scale_x + frame.scale_y) * 0.5)
            .translate(frame.translate_x, frame.translate_y)
            .child(self.layer());

        Stack::new(children![background, content,])
    }

    // -----------------------------------------------------
    // Panel Window
    // -----------------------------------------------------

    pub fn window(&self, monitor: &Monitor) -> LayerWindow {
        if !self.is_shown(monitor) {
            return Panels::hidden(PANEL_NAMESPACE);
        }

        self.panel_window(monitor)
    }

    fn panel_window(&self, monitor: &Monitor) -> LayerWindow {
        let frame = self.animation_frame();

        let (width, height) = Self::perc(PANEL_WIDTH, PANEL_HEIGHT, monitor);

        let layout = self.layout(frame);

        Panels::window(
            Self::region(),
            (width, height),
            PANEL_NAMESPACE,
            monitor,
            PANEL_MARGIN,
            frame,
        )
        .child(layout)
    }
}

// ---------------------------------------------------------
// Service
// ---------------------------------------------------------

impl Service for System {
    fn new() -> Self {
        System::new()
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

// ---------------------------------------------------------
// Default
// ---------------------------------------------------------

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}

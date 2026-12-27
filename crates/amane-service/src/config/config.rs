use amane_panels::animations::AnimationPreset;
use amane_theme::{ ThemeMode, ThemeVariant};
use serde::{Deserialize, Serialize};

use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Debug, Clone)]
pub enum PanelTheme {
    Shader {
        path: PathBuf,
        values: Vec<[f32; 4]>,
    },
    Solid {
        colour: String,
    },
}

// ============================================================
// Compositor
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Compositor {
    Niri,

    #[default]
    Hyprland,

    Sway,
}

// ============================================================
// Shader Theme Type
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ShaderThemeType {
    /// Built-in WGSL shader.
    #[default]
    ShaderPreset,

    /// User-provided WGSL shader.
    Shader,

    /// Theme generated from the current wallpaper.
    WallPaper,

    /// Conventional solid theme.
    Solid,
}

// ============================================================
// Shader Selection
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ShaderSelection {
    #[default]
    Glass,

    Blur,
    Wave,

    /// Used only with ShaderThemeType::Shader.
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ShaderValue {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl ShaderValue {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    pub const fn into_array(self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }
}

impl Default for ShaderValue {
    fn default() -> Self {
        Self::new(0.0, 0.0, 0.0, 0.0)
    }
}

// ============================================================
// Effective Theme
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveTheme {
    SolidTheme,
    WallpaperBased,
    ShaderPreset,
    CustomShader,
}

// ============================================================
// Wallpaper Configuration
// ============================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WallpaperLayout {
    /// Uniform grid of wallpaper thumbnails.
    #[default]
    Grid,

    /// Horizontally arranged wallpaper carousel.
    Horizontal,

    /// Vertically arranged wallpaper list.
    Vertical,

    /// Different-sized wallpaper cards in a vertical layout.
    Collage,

    /// Angled wallpaper presentation.
    SideAngle,
}

// ============================================================
// Wallpaper Animation - Planned for v2
// ============================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WallpaperTransition {
    #[default]
    NoTransition,

    /// Texture-based transitions.
    Texture,

    /// Advanced wallpaper transition effects.
    Aww,
    WGSLBased,
    Crossfade,
    ZoomPan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WallpaperConfig {
    /// Directory containing wallpaper images.
    pub folder: PathBuf,

    /// Wallpaper presentation layout.
    pub layout: WallpaperLayout,

    /// Number of columns used by Grid layout.
    pub columns: u8,

    /// Spacing between wallpaper items.
    pub item_spacing: f32,
}

impl Default for WallpaperConfig {
    fn default() -> Self {
        Self {
            folder: PathBuf::from("~/Pictures/Wallpapers"),
            layout: WallpaperLayout::Grid,
            columns: 3,
            item_spacing: 12.0,
        }
    }
}

impl WallpaperConfig {
    pub fn columns(&self) -> usize {
        self.columns.clamp(1, 8) as usize
    }

    pub fn spacing(&self) -> f32 {
        self.item_spacing.max(0.0)
    }
}

// ============================================================
// Root Configuration
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub compositor: Compositor,

    pub animation: AnimationConfig,

    pub shader: ShaderConfig,

    pub appearance: AppearanceConfig,

    pub wallpaper: WallpaperConfig,

    pub keybinds: BTreeMap<String, String>,

    pub monitors: Vec<MonitorConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            compositor: Compositor::default(),
            animation: AnimationConfig::default(),
            shader: ShaderConfig::default(),
            appearance: AppearanceConfig::default(),
            wallpaper: WallpaperConfig::default(),
            keybinds: BTreeMap::new(),
            monitors: Vec::new(),
        }
    }
}

// ============================================================
// Configuration Implementation
// ============================================================

impl Config {
    // --------------------------------------------------------
    // Panel Theme Resolution
    // --------------------------------------------------------

    /// Resolves the effective panel rendering theme.
    pub fn resolve_panel_theme(&self) -> PanelTheme {
        match self.effective_theme() {
            EffectiveTheme::ShaderPreset => match self.builtin_shader_path() {
                Some(path) => PanelTheme::Shader {
                    path,
                    values: self.default_shader_values(),
                },

                None => self.solid_panel_theme(),
            },

            EffectiveTheme::CustomShader => match self.custom_shader_path() {
                Some(path) => PanelTheme::Shader {
                    path,
                    values: self.default_shader_values(),
                },

                None => self.solid_panel_theme(),
            },

            EffectiveTheme::WallpaperBased => {
                // TODO: Resolve wallpaper-derived shader colours.
                self.solid_panel_theme()
            }

            EffectiveTheme::SolidTheme => self.solid_panel_theme(),
        }
    }

    /// Default shader parameters.
    pub fn default_shader_values(&self) -> Vec<[f32; 4]> {
        vec![
            [0.075, 0.085, 0.105, 0.76],
            [0.20, 0.23, 0.28, 0.65],
            [0.75, 0.82, 0.95, 0.075],
            [0.85, 0.90, 1.00, 0.11],
            [0.48, 0.56, 0.70, 0.12],
            [0.055, 0.018, 0.0, 0.0],
            [1.4, 0.35, 0.12, 8.0],
        ]
    }

    /// Resolves the fallback solid theme.
    fn solid_panel_theme(&self) -> PanelTheme {
        let theme = ThemeMode::new();

        PanelTheme::Solid {
            colour: theme.colours.surface.clone(),
        }
    }
    // --------------------------------------------------------
    // Animation
    // --------------------------------------------------------

    /// Returns the configured animation preset.
    pub fn animation_preset(&self) -> AnimationPreset {
        if !self.animation.enabled {
            return AnimationPreset::NoAnimation;
        }

        match self.animation.preset.as_str() {
            "NoAnimation" => AnimationPreset::NoAnimation,

            "TiltInTR" => AnimationPreset::TiltInTR,
            "TiltInTL" => AnimationPreset::TiltInTL,
            "TiltInBR" => AnimationPreset::TiltInBR,
            "TiltInBL" => AnimationPreset::TiltInBL,

            "FadeIn" => AnimationPreset::FadeIn,
            "FadeInTop" => AnimationPreset::FadeInTop,
            "FadeInBottom" => AnimationPreset::FadeInBottom,
            "FadeInLeft" => AnimationPreset::FadeInLeft,
            "FadeInRight" => AnimationPreset::FadeInRight,

            "SlideInTop" => AnimationPreset::SlideInTop,
            "SlideInBottom" => AnimationPreset::SlideInBottom,
            "SlideInLeft" => AnimationPreset::SlideInLeft,
            "SlideInRight" => AnimationPreset::SlideInRight,

            "ScaleInCenter" => AnimationPreset::ScaleInCenter,
            "ScaleInTop" => AnimationPreset::ScaleInTop,
            "ScaleInBottom" => AnimationPreset::ScaleInBottom,

            "FlipInX" => AnimationPreset::FlipInX,
            "FlipInY" => AnimationPreset::FlipInY,

            "SwingInRight" => AnimationPreset::SwingInRight,
            "BounceIn" => AnimationPreset::BounceIn,
            "RollIn" => AnimationPreset::RollIn,
            "SwirlIn" => AnimationPreset::SwirlIn,

            _ => {
                eprintln!(
                    "Unknown animation preset '{}'. Using SwingInRight.",
                    self.animation.preset
                );

                AnimationPreset::SwingInRight
            }
        }
    }

    /// Returns the configured animation duration.
    pub fn animation_duration(&self) -> Duration {
        if self.animation.enabled {
            Duration::from_millis(self.animation.duration)
        } else {
            Duration::ZERO
        }
    }

    // --------------------------------------------------------
    // Theme Resolution
    // --------------------------------------------------------

    /// Determines the effective rendering strategy.
    pub fn effective_theme(&self) -> EffectiveTheme {
        match self.shader.r#type {
            ShaderThemeType::ShaderPreset => EffectiveTheme::ShaderPreset,

            ShaderThemeType::Shader => EffectiveTheme::CustomShader,

            ShaderThemeType::WallPaper => EffectiveTheme::WallpaperBased,

            ShaderThemeType::Solid => EffectiveTheme::SolidTheme,
        }
    }

    /// Returns the selected Light/Dark theme variant.
    pub fn theme_variant(&self) -> ThemeVariant {
        self.shader.theme
    }

    // --------------------------------------------------------
    // Built-in Shader Resolution
    // --------------------------------------------------------

    /// Returns the built-in shader filename.
    pub fn builtin_shader_name(&self) -> Option<&'static str> {
        if self.shader.r#type != ShaderThemeType::ShaderPreset {
            return None;
        }

        match self.shader.shader {
            ShaderSelection::Glass => Some("glass.wgsl"),

            ShaderSelection::Blur => Some("blur.wgsl"),

            ShaderSelection::Wave => Some("wave.wgsl"),

            ShaderSelection::Custom => None,
        }
    }

    /// Resolves a built-in shader path.
    ///
    /// Directory:
    /// src/theme/shader/
    pub fn builtin_shader_path(&self) -> Option<PathBuf> {
        let filename = self.builtin_shader_name()?;

        Some(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join("theme")
                .join("shader")
                .join(filename),
        )
    }

    // --------------------------------------------------------
    // Custom Shader Resolution
    // --------------------------------------------------------

    /// Returns the configured custom WGSL shader path.
    pub fn custom_shader_path(&self) -> Option<PathBuf> {
        if self.shader.r#type != ShaderThemeType::Shader {
            return None;
        }

        if self.shader.shader != ShaderSelection::Custom {
            return None;
        }

        self.shader.path.as_deref().map(expand_path)
    }

    // --------------------------------------------------------
    // Unified Shader Resolution
    // --------------------------------------------------------

    /// Returns the shader path according to the selected mode.
    ///
    /// Wallpaper and Solid modes do not use WGSL shader files.
    pub fn shader_path(&self) -> Option<PathBuf> {
        match self.effective_theme() {
            EffectiveTheme::ShaderPreset => self.builtin_shader_path(),

            EffectiveTheme::CustomShader => self.custom_shader_path(),

            EffectiveTheme::WallpaperBased | EffectiveTheme::SolidTheme => None,
        }
    }

    /// Indicates whether the selected mode requires WGSL.
    pub fn requires_shader(&self) -> bool {
        matches!(
            self.effective_theme(),
            EffectiveTheme::ShaderPreset | EffectiveTheme::CustomShader
        )
    }

    // --------------------------------------------------------
    // Shader Properties
    // --------------------------------------------------------

    pub fn shader_opacity(&self) -> f32 {
        self.shader.opacity
    }

    pub fn shader_blur(&self) -> bool {
        self.shader.blur
    }

    pub fn shader_enabled(&self) -> bool {
        self.shader.use_shader
    }

    // --------------------------------------------------------
    // Appearance
    // --------------------------------------------------------

    pub fn corner_radius(&self) -> f32 {
        self.appearance.round
    }

    pub fn border_size(&self) -> f32 {
        self.appearance.border_size
    }

    pub fn opacity(&self) -> f32 {
        self.appearance.opacity
    }

    // --------------------------------------------------------
    // Configuration Normalization
    // --------------------------------------------------------

    /// Normalizes configuration values and synchronizes
    /// the legacy use_shader field with the selected mode.
    pub fn normalize(&mut self) {
        // Appearance
        self.appearance.round = self.appearance.round.max(0.0);

        self.appearance.border_size = self.appearance.border_size.max(0.0);

        self.appearance.opacity = self.appearance.opacity.clamp(0.0, 1.0);

        // Shader
        self.shader.opacity = self.shader.opacity.clamp(0.0, 1.0);

        self.shader.use_shader = matches!(
            self.shader.r#type,
            ShaderThemeType::ShaderPreset | ShaderThemeType::Shader
        );

        // Validate custom shader selection.
        if self.shader.r#type == ShaderThemeType::Shader {
            if self.shader.shader != ShaderSelection::Custom {
                eprintln!(
                    "Shader type requires shader = Custom. \
                     Falling back to Custom selection."
                );

                self.shader.shader = ShaderSelection::Custom;
            }

            if self.shader.path.is_none() {
                eprintln!("Warning: Custom shader selected without a path.");
            }
        }

        // Built-in shaders cannot use Custom selection.
        if self.shader.r#type == ShaderThemeType::ShaderPreset
            && self.shader.shader == ShaderSelection::Custom
        {
            eprintln!(
                "Custom shader cannot be used with ShaderPreset. \
                 Falling back to Glass."
            );

            self.shader.shader = ShaderSelection::Glass;
        }

        // Normalize custom shader path.
        if let Some(path) = self.shader.path.as_mut() {
            *path = expand_path(path);
        }

        // Monitors
        for monitor in &mut self.monitors {
            monitor.scale = monitor.scale.clamp(0.5, 3.0);

            if let Some(opacity) = monitor.opacity.as_mut() {
                *opacity = opacity.clamp(0.0, 1.0);
            }
        }
    }
}

// ============================================================
// Path Utilities
// ============================================================

/// Expands ~/ into the user's home directory.
pub fn expand_path(path: &Path) -> PathBuf {
    let value = path.to_string_lossy();

    if value == "~" {
        return env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| path.to_path_buf());
    }

    if let Some(relative) = value.strip_prefix("~/") {
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home).join(relative);
        }
    }

    path.to_path_buf()
}

// ============================================================
// Animation Configuration
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AnimationConfig {
    pub enabled: bool,

    /// Animation preset name.
    pub preset: String,

    /// Animation duration in milliseconds.
    pub duration: u64,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            preset: "SwingInRight".to_owned(),
            duration: 650,
        }
    }
}

// ============================================================
// Shader Configuration
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShaderConfig {
    pub blur: bool,
    pub opacity: f32,
    pub path: Option<PathBuf>,
    pub shader: ShaderSelection,
    pub theme: ThemeVariant,
    pub r#type: ShaderThemeType,
    pub use_shader: bool,
    pub values: Vec<ShaderValue>,
}

impl Default for ShaderConfig {
    fn default() -> Self {
        Self {
            blur: true,
            opacity: 1.0,
            path: None,
            shader: ShaderSelection::Glass,
            theme: ThemeVariant::Dark,
            r#type: ShaderThemeType::Solid,
            use_shader: false,
            values: vec![
                ShaderValue::new(0.075, 0.085, 0.105, 0.76),
                ShaderValue::new(0.20, 0.23, 0.28, 0.65),
                ShaderValue::new(0.75, 0.82, 0.95, 0.075),
                ShaderValue::new(0.85, 0.90, 1.00, 0.11),
                ShaderValue::new(0.48, 0.56, 0.70, 0.12),
                ShaderValue::new(0.055, 0.018, 0.0, 0.0),
                ShaderValue::new(1.4, 0.35, 0.12, 8.0),
            ],
        }
    }
}
// ============================================================
// Appearance Configuration
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceConfig {
    /// Panel and window corner radius.
    pub round: f32,

    /// Border thickness.
    pub border_size: f32,

    /// General interface opacity.
    pub opacity: f32,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            round: 20.0,
            border_size: 1.0,
            opacity: 1.0,
        }
    }
}

// ============================================================
// Monitor Configuration
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MonitorConfig {
    /// Monitor name.
    pub name: String,

    /// Display scale factor.
    pub scale: f32,

    /// Optional refresh rate in Hz.
    pub refresh_rate: Option<u32>,

    /// Whether this monitor is enabled.
    pub enabled: bool,

    /// Optional monitor-specific opacity.
    pub opacity: Option<f32>,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            scale: 1.0,
            refresh_rate: None,
            enabled: true,
            opacity: None,
        }
    }
}

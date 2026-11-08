use serde::{Deserialize, Serialize};

/// Defines how Amane generates its visual theme.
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

/// Identifies the selected shader.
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

/// Defines the preferred colour variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ThemeVariant {
    Light,

    #[default]
    Dark,
}

/// Represents the resolved theme implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectiveTheme {
    SolidTheme,
    WallpaperBased,
    ShaderPreset,
    CustomShader,
}

/// Defines the active colour mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Custom,
}

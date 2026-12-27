use super::*;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use super::*;
use amane_theme::{ ThemeVariant};
use amane_panels::AnimationPreset;
use std::time::Duration;
static TEMP_ID: AtomicUsize = AtomicUsize::new(0);

// ============================================================
// Test Utilities
// ============================================================

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);

        let path =
            std::env::temp_dir().join(format!("amane-config-test-{}-{id}", std::process::id()));

        fs::create_dir_all(&path).unwrap();

        Self(path)
    }

    fn write(&self, filename: &str, contents: &str) {
        fs::write(self.0.join(filename), contents).unwrap();
    }

    fn path(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// ============================================================
// Default Configuration
// ============================================================

#[test]
fn default_config_is_valid() {
    let config = Config::default();

    assert_eq!(config.compositor, Compositor::Hyprland);
    assert!(config.animation.enabled);
    assert_eq!(config.animation.duration, 650);
    assert_eq!(config.animation.preset, "SwingInRight");

    assert_eq!(config.appearance.round, 20.0);
    assert_eq!(config.appearance.border_size, 1.0);
    assert_eq!(config.appearance.opacity, 1.0);

    assert_eq!(config.shader.r#type, ShaderThemeType::Solid);
    assert_eq!(config.shader.theme, ThemeVariant::Dark);

    assert_eq!(config.wallpaper.layout, WallpaperLayout::Grid);
    assert_eq!(config.wallpaper.columns, 3);

    assert!(config.monitors.is_empty());
    assert!(config.keybinds.is_empty());
}

#[test]
fn default_shader_is_disabled() {
    let config = Config::default();

    assert!(!config.shader_enabled());
    assert!(!config.requires_shader());
    assert_eq!(config.shader_opacity(), 1.0);
    assert!(config.shader_blur());
}

// ============================================================
// TOML Parsing
// ============================================================

#[test]
fn parse_toml_successfully() {
    let source = r#"
        compositor = "niri"

        [appearance]
        round = 15.0
        border_size = 2.0
        opacity = 0.85

        [animation]
        enabled = true
        preset = "FadeIn"
        duration = 400
    "#;

    let config = parser::parse_toml(source).unwrap();

    assert_eq!(config.compositor, Compositor::Niri);
    assert_eq!(config.appearance.round, 15.0);
    assert_eq!(config.appearance.border_size, 2.0);
    assert_eq!(config.appearance.opacity, 0.85);

    assert_eq!(config.animation.preset, "FadeIn");
    assert_eq!(config.animation.duration, 400);
}

#[test]
fn parse_toml_uses_default_for_missing_fields() {
    let source = r#"
        [appearance]
        round = 30.0
    "#;

    let config = parser::parse_toml(source).unwrap();

    assert_eq!(config.appearance.round, 30.0);
    assert_eq!(config.compositor, Compositor::Hyprland);
    assert_eq!(config.animation.duration, 650);
}

#[test]
fn parse_invalid_toml_returns_error() {
    let source = r#"
        [appearance
        round = 20
    "#;

    assert!(parser::parse_toml(source).is_err());
}

// ============================================================
// Lua Parsing
// ============================================================

#[test]
fn parse_lua_successfully() {
    let source = r#"
        return {
            appearance = {
                round = 35.0,
                border_size = 2.0,
                opacity = 0.9
            },

            animation = {
                enabled = true,
                preset = "BounceIn",
                duration = 500
            }
        }
    "#;

    let config = parser::parse_lua(source).unwrap();

    assert_eq!(config.appearance.round, 35.0);
    assert_eq!(config.appearance.border_size, 2.0);
    assert_eq!(config.appearance.opacity, 0.9);

    assert_eq!(config.animation.preset, "BounceIn");
    assert_eq!(config.animation.duration, 500);
}

#[test]
fn parse_invalid_lua_returns_error() {
    let source = r#"
        return {
            appearance = {
                round =
            }
        }
    "#;

    assert!(parser::parse_lua(source).is_err());
}

// ============================================================
// Configuration Loading
// ============================================================

#[test]
fn load_toml_file() {
    let directory = TestDirectory::new();

    directory.write(
        "config.toml",
        r#"
            [appearance]
            round = 42.0
        "#,
    );

    let config = parser::load(directory.path().join("config.toml")).unwrap();

    assert_eq!(config.appearance.round, 42.0);
}

#[test]
fn load_lua_file() {
    let directory = TestDirectory::new();

    directory.write(
        "config.lua",
        r#"
            return {
                appearance = {
                    round = 45.0
                }
            }
        "#,
    );

    let config = parser::load(directory.path().join("config.lua")).unwrap();

    assert_eq!(config.appearance.round, 45.0);
}

#[test]
fn unsupported_extension_returns_error() {
    let directory = TestDirectory::new();

    directory.write("config.json", "{}");

    assert!(parser::load(directory.path().join("config.json")).is_err());
}

// ============================================================
// Default Configuration Priority
// ============================================================

#[test]
fn toml_has_priority_over_lua() {
    let directory = TestDirectory::new();

    directory.write(
        "config.toml",
        r#"
            [appearance]
            round = 50.0
        "#,
    );

    directory.write(
        "config.lua",
        r#"
            return {
                appearance = {
                    round = 100.0
                }
            }
        "#,
    );

    let config = parser::load_default_from(directory.path()).unwrap();

    assert_eq!(config.appearance.round, 50.0);
}

#[test]
fn toml_loads_when_lua_is_missing() {
    let directory = TestDirectory::new();

    directory.write(
        "config.toml",
        r#"
            [appearance]
            round = 25.0
        "#,
    );

    let config = parser::load_default_from(directory.path()).unwrap();

    assert_eq!(config.appearance.round, 25.0);
}

#[test]
fn lua_loads_when_toml_is_missing() {
    let directory = TestDirectory::new();

    directory.write(
        "config.lua",
        r#"
            return {
                appearance = {
                    round = 60.0
                }
            }
        "#,
    );

    let config = parser::load_default_from(directory.path()).unwrap();

    assert_eq!(config.appearance.round, 60.0);
}

#[test]
fn default_config_loads_when_both_files_are_missing() {
    let directory = TestDirectory::new();

    let config = parser::load_default_from(directory.path()).unwrap();

    assert_eq!(config.appearance.round, 20.0);
    assert_eq!(config.compositor, Compositor::Hyprland);
}

// ============================================================
// Configuration Normalization
// ============================================================

#[test]
fn normalize_appearance_values() {
    let mut config = Config::default();

    config.appearance.round = -10.0;
    config.appearance.border_size = -5.0;
    config.appearance.opacity = 2.0;

    config.normalize();

    assert_eq!(config.appearance.round, 0.0);
    assert_eq!(config.appearance.border_size, 0.0);
    assert_eq!(config.appearance.opacity, 1.0);
}

#[test]
fn normalize_shader_values() {
    let mut config = Config::default();

    config.shader.r#type = ShaderThemeType::Shader;
    config.shader.shader = ShaderSelection::Glass;
    config.shader.opacity = 2.0;

    config.normalize();

    assert_eq!(config.shader.shader, ShaderSelection::Custom);
    assert_eq!(config.shader.opacity, 1.0);
    assert!(config.shader.use_shader);
}

#[test]
fn normalize_shader_preset_custom_selection() {
    let mut config = Config::default();

    config.shader.r#type = ShaderThemeType::ShaderPreset;
    config.shader.shader = ShaderSelection::Custom;

    config.normalize();

    assert_eq!(config.shader.shader, ShaderSelection::Glass);
}

#[test]
fn normalize_solid_theme_disables_shader() {
    let mut config = Config::default();

    config.shader.r#type = ShaderThemeType::Solid;
    config.shader.use_shader = true;

    config.normalize();

    assert!(!config.shader.use_shader);
}

#[test]
fn normalize_monitor_values() {
    let mut config = Config::default();

    config.monitors.push(MonitorConfig {
        name: "HDMI-A-1".to_owned(),
        scale: 5.0,
        opacity: Some(-1.0),
        ..Default::default()
    });

    config.normalize();

    assert_eq!(config.monitors[0].scale, 3.0);
    assert_eq!(config.monitors[0].opacity, Some(0.0));
}

// ============================================================
// Theme Resolution
// ============================================================

#[test]
fn effective_theme_resolution() {
    let mut config = Config::default();

    assert_eq!(config.effective_theme(), EffectiveTheme::SolidTheme);

    config.shader.r#type = ShaderThemeType::ShaderPreset;
    assert_eq!(config.effective_theme(), EffectiveTheme::ShaderPreset);

    config.shader.r#type = ShaderThemeType::Shader;
    assert_eq!(config.effective_theme(), EffectiveTheme::CustomShader);

    config.shader.r#type = ShaderThemeType::WallPaper;
    assert_eq!(config.effective_theme(), EffectiveTheme::WallpaperBased);
}

#[test]
fn theme_variant_resolution() {
    let mut config = Config::default();

    assert_eq!(config.theme_variant(), ThemeVariant::Dark);

    config.shader.theme = ThemeVariant::Light;

    assert_eq!(config.theme_variant(), ThemeVariant::Light);
}

#[test]
fn builtin_shader_resolution() {
    let mut config = Config::default();

    config.shader.r#type = ShaderThemeType::ShaderPreset;

    config.shader.shader = ShaderSelection::Glass;
    assert_eq!(config.builtin_shader_name(), Some("glass.wgsl"));

    config.shader.shader = ShaderSelection::Blur;
    assert_eq!(config.builtin_shader_name(), Some("blur.wgsl"));

    config.shader.shader = ShaderSelection::Wave;
    assert_eq!(config.builtin_shader_name(), Some("wave.wgsl"));

    config.shader.shader = ShaderSelection::Custom;
    assert_eq!(config.builtin_shader_name(), None);
}

#[test]
fn custom_shader_resolution() {
    let mut config = Config::default();

    config.shader.r#type = ShaderThemeType::Shader;
    config.shader.shader = ShaderSelection::Custom;
    config.shader.path = Some(PathBuf::from("/tmp/custom.wgsl"));

    assert_eq!(
        config.custom_shader_path(),
        Some(PathBuf::from("/tmp/custom.wgsl"))
    );
}

#[test]
fn solid_theme_does_not_require_shader() {
    let config = Config::default();

    assert!(!config.requires_shader());
    assert_eq!(config.shader_path(), None);
}

// ============================================================
// Animation
// ============================================================

#[test]
fn animation_preset_resolution() {
    let mut config = Config::default();

    config.animation.preset = "FadeIn".to_owned();

    assert!(matches!(config.animation_preset(), AnimationPreset::FadeIn));

    config.animation.preset = "BounceIn".to_owned();

    assert!(matches!(
        config.animation_preset(),
        AnimationPreset::BounceIn
    ));
}

#[test]
fn disabled_animation_returns_no_animation() {
    let mut config = Config::default();

    config.animation.enabled = false;

    assert!(matches!(
        config.animation_preset(),
        AnimationPreset::NoAnimation
    ));

    assert_eq!(config.animation_duration(), Duration::ZERO);
}

#[test]
fn animation_duration_is_correct() {
    let mut config = Config::default();

    config.animation.enabled = true;
    config.animation.duration = 500;

    assert_eq!(config.animation_duration(), Duration::from_millis(500));
}

// ============================================================
// Wallpaper Configuration
// ============================================================

#[test]
fn wallpaper_defaults_are_valid() {
    let wallpaper = WallpaperConfig::default();

    assert_eq!(wallpaper.layout, WallpaperLayout::Grid);
    assert_eq!(wallpaper.columns(), 3);
    assert_eq!(wallpaper.spacing(), 12.0);
}

#[test]
fn wallpaper_columns_are_clamped() {
    let mut wallpaper = WallpaperConfig::default();

    wallpaper.columns = 0;
    assert_eq!(wallpaper.columns(), 1);

    wallpaper.columns = 20;
    assert_eq!(wallpaper.columns(), 8);
}

#[test]
fn wallpaper_spacing_cannot_be_negative() {
    let mut wallpaper = WallpaperConfig::default();

    wallpaper.item_spacing = -10.0;

    assert_eq!(wallpaper.spacing(), 0.0);
}

// ============================================================
// Path Utilities
// ============================================================

#[test]
fn expand_absolute_path() {
    let path = PathBuf::from("/tmp/amane/config");

    assert_eq!(expand_path(&path), path);
}

#[test]
fn expand_tilde_path_without_tilde_substitution() {
    let path = PathBuf::from("relative/config");

    assert_eq!(expand_path(&path), path);
}

#[test]
fn expand_tilde_path() {
    let home = std::env::var_os("HOME").map(PathBuf::from);

    if let Some(home) = home {
        let path = PathBuf::from("~/Pictures/Wallpapers");

        assert_eq!(expand_path(&path), home.join("Pictures/Wallpapers"));
    }
}

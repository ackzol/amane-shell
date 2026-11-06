pub mod colour;
pub mod shader;
pub mod theme;
pub mod types;

pub use colour::{ColourScheme, extract_wallpaper_palette, fade_hex};

pub use theme::ThemeMode;

pub use types::{EffectiveTheme, ShaderSelection, ShaderThemeType, Theme, ThemeVariant};


#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // --------------------------------------------------
    // Colour Scheme Tests
    // --------------------------------------------------

    #[test]
    fn test_default_colour_scheme() {
        let scheme = ColourScheme::default();

        assert_eq!(scheme, ColourScheme::dark());
    }

    #[test]
    fn test_dark_colour_scheme() {
        let scheme = ColourScheme::dark();

        assert_eq!(scheme.primary, "#89B4FA");
        assert_eq!(scheme.background, "#141414b3");
        assert_eq!(scheme.text, "#CDD6F4");
    }

    #[test]
    fn test_light_colour_scheme() {
        let scheme = ColourScheme::light();

        assert_eq!(scheme.primary, "#1D4ED8");
        assert_eq!(scheme.background, "#F8FAFC");
        assert_eq!(scheme.text, "#0F172A");
    }

    // --------------------------------------------------
    // Alpha Tests
    // --------------------------------------------------

    #[test]
    fn test_fade_hex() {
        assert_eq!(fade_hex("#FFFFFF", 0.5), "#FFFFFF80");
    }

    #[test]
    fn test_fade_hex_existing_alpha() {
        assert_eq!(fade_hex("#FFFFFF80", 0.5), "#FFFFFF40");
    }

    #[test]
    fn test_fade_hex_full_opacity() {
        assert_eq!(fade_hex("#FFFFFF", 1.0), "#FFFFFFFF");
    }

    #[test]
    fn test_fade_hex_zero_opacity() {
        assert_eq!(fade_hex("#FFFFFF", 0.0), "#FFFFFF00");
    }

    #[test]
    fn test_fade_hex_clamps_opacity() {
        assert_eq!(fade_hex("#FFFFFF", 2.0), "#FFFFFFFF");
        assert_eq!(fade_hex("#FFFFFF", -1.0), "#FFFFFF00");
    }

    #[test]
    fn test_fade_hex_invalid_input() {
        assert_eq!(fade_hex("invalid", 0.5), "invalid");
        assert_eq!(fade_hex("#FFF", 0.5), "#FFF");
    }

    // --------------------------------------------------
    // Faded Colour Scheme Tests
    // --------------------------------------------------

    #[test]
    fn test_faded_colour_scheme() {
        let scheme = ColourScheme::dark();
        let faded = scheme.faded(0.5);

        assert_eq!(faded.background, "#1414145A");
        assert_eq!(faded.surface, "#5050505A");

        // Unmodified colours remain unchanged.
        assert_eq!(faded.primary, scheme.primary);
        assert_eq!(faded.text, scheme.text);
    }

    #[test]
    fn test_faded_scheme_does_not_modify_original() {
        let scheme = ColourScheme::dark();
        let original = scheme.clone();

        let _faded = scheme.faded(0.5);

        assert_eq!(scheme, original);
    }

    // --------------------------------------------------
    // Theme Mode Tests
    // --------------------------------------------------

    #[test]
    fn test_default_theme_mode() {
        let theme = ThemeMode::default();

        assert_eq!(theme.mode, Theme::Dark);
        assert_eq!(theme.colours, ColourScheme::dark());
    }

    #[test]
    fn test_create_dark_theme() {
        let theme = ThemeMode::with_theme(Theme::Dark);

        assert_eq!(theme.mode, Theme::Dark);
        assert_eq!(theme.colours, ColourScheme::dark());
    }

    #[test]
    fn test_create_light_theme() {
        let theme = ThemeMode::with_theme(Theme::Light);

        assert_eq!(theme.mode, Theme::Light);
        assert_eq!(theme.colours, ColourScheme::light());
    }

    #[test]
    fn test_create_custom_theme() {
        let colours = ColourScheme::light();
        let theme = ThemeMode::with_custom_colours(colours.clone());

        assert_eq!(theme.mode, Theme::Custom);
        assert_eq!(theme.colours, colours);
    }

    #[test]
    fn test_switch_theme() {
        let mut theme = ThemeMode::new();

        theme.set_theme(Theme::Light);

        assert_eq!(theme.mode, Theme::Light);
        assert_eq!(theme.colours, ColourScheme::light());

        theme.set_theme(Theme::Dark);

        assert_eq!(theme.mode, Theme::Dark);
        assert_eq!(theme.colours, ColourScheme::dark());
    }

    #[test]
    fn test_switch_to_custom_resets_palette() {
        let mut theme = ThemeMode::with_custom_colours(
            ColourScheme::light(),
        );

        theme.set_theme(Theme::Custom);

        assert_eq!(theme.mode, Theme::Custom);
        assert_eq!(theme.colours, ColourScheme::dark());
    }

    // --------------------------------------------------
    // Wallpaper Palette Tests
    // --------------------------------------------------

    #[test]
    fn test_wallpaper_missing_file() {
        let result = ThemeMode::from_wallpaper(
            Path::new("/tmp/amane-nonexistent-wallpaper.png"),
        );

        assert!(result.is_err());
    }

    // --------------------------------------------------
    // Enum Tests
    // --------------------------------------------------

    #[test]
    fn test_default_theme_variant() {
        assert_eq!(ThemeVariant::default(), ThemeVariant::Dark);
    }

    #[test]
    fn test_default_shader_selection() {
        assert_eq!(ShaderSelection::default(), ShaderSelection::Glass);
    }

    #[test]
    fn test_default_shader_theme_type() {
        assert_eq!(
            ShaderThemeType::default(),
            ShaderThemeType::ShaderPreset
        );
    }
}

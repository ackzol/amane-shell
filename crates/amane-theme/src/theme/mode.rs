
use std::path::Path;

use crate::{
    colour::{ColourScheme, extract_wallpaper_palette},
    types::Theme,
};

/// Represents the currently resolved theme and its colour palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeMode {
    pub mode: Theme,
    pub colours: ColourScheme,
}

impl ThemeMode {
    /// Creates a theme using the default dark palette.
    pub fn new() -> Self {
        Self::with_theme(Theme::Dark)
    }

    /// Creates a theme with the specified palette.
    pub fn with_theme(mode: Theme) -> Self {
        let colours = match mode {
            Theme::Dark => ColourScheme::dark(),
            Theme::Light => ColourScheme::light(),
            Theme::Custom => ColourScheme::default(),
        };

        Self { mode, colours }
    }

    /// Creates a theme with a custom colour palette.
    pub fn with_custom_colours(colours: ColourScheme) -> Self {
        Self {
            mode: Theme::Custom,
            colours,
        }
    }

    /// Changes the active theme.
    ///
    /// Custom colours are replaced with the selected built-in palette.
    pub fn set_theme(&mut self, mode: Theme) {
        *self = Self::with_theme(mode);
    }

    /// Creates a theme using colours extracted from a wallpaper.
    pub fn from_wallpaper(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let colours = extract_wallpaper_palette(path)?;

        Ok(Self::with_custom_colours(colours))
    }

    /// Compatibility method for existing Amane code.
    pub fn set_theme_with_image(
        path: &Path,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::from_wallpaper(path)
    }
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::new()
    }
}

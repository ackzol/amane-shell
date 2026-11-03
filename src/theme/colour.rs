use color_thief::{ColorFormat, get_palette};
use image::ImageReader;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColourScheme {
    // Brand colors
    pub primary: String,
    pub secondary: String,
    pub accent: String,

    // Background colors
    pub background: String,
    pub surface: String,
    pub surface_variant: String,
    pub overlay: String,

    // Text colors
    pub text: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub text_disabled: String,
    pub text_inverse: String,

    // Border colors
    pub border: String,
    pub border_subtle: String,
    pub border_focused: String,

    // Interactive states
    pub hover: String,
    pub pressed: String,
    pub selected: String,
    pub focus_ring: String,

    // Status colors
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeMode {
    pub mode: Theme,
    pub colours: ColourScheme,
}

fn fade_hex(hex: &str, fade: f32) -> String {
    let h = hex.trim_start_matches('#');

    let (rgb, alpha) = match h.len() {
        6 => (&h[..6], 255u8),
        8 => (&h[..6], u8::from_str_radix(&h[6..8], 16).unwrap_or(255)),
        _ => return hex.to_owned(),
    };

    let alpha = (alpha as f32 * fade.clamp(0.0, 1.0)).round() as u8;
    format!("#{rgb}{alpha:02X}")
}

impl ColourScheme {
    pub fn dark() -> Self {
        Self {
            primary: "#89B4FA".into(),
            secondary: "#CBA6F7".into(),
            accent: "#94E2D5".into(),

            background: "#141414b3".into(),
            surface: "#505050b3".into(),
            surface_variant: "#313244".into(),
            overlay: "#45475A".into(),

            text: "#CDD6F4".into(),
            text_secondary: "#BAC2DE".into(),
            text_muted: "#A6ADC8".into(),
            text_disabled: "#6C7086".into(),
            text_inverse: "#11111B".into(),

            border: "#45475A".into(),
            border_subtle: "#313244".into(),
            border_focused: "#89B4FA".into(),

            hover: "#313244".into(),
            pressed: "#45475A".into(),
            selected: "#45475A".into(),
            focus_ring: "#89B4FA".into(),

            success: "#A6E3A1".into(),
            warning: "#F9E2AF".into(),
            error: "#F38BA8".into(),
            info: "#89DCEB".into(),
        }
    }

    pub fn light() -> Self {
        Self {
            primary: "#1D4ED8".into(),
            secondary: "#7C3AED".into(),
            accent: "#0F766E".into(),

            background: "#F8FAFC".into(),
            surface: "#FFFFFF".into(),
            surface_variant: "#F1F5F9".into(),
            overlay: "#E2E8F0".into(),

            text: "#0F172A".into(),
            text_secondary: "#334155".into(),
            text_muted: "#64748B".into(),
            text_disabled: "#94A3B8".into(),
            text_inverse: "#FFFFFF".into(),

            border: "#CBD5E1".into(),
            border_subtle: "#E2E8F0".into(),
            border_focused: "#2563EB".into(),

            hover: "#E2E8F0".into(),
            pressed: "#CBD5E1".into(),
            selected: "#DBEAFE".into(),
            focus_ring: "#3B82F6".into(),

            success: "#15803D".into(),
            warning: "#A16207".into(),
            error: "#B91C1C".into(),
            info: "#0369A1".into(),
        }
    }

    pub fn faded(&self, fade: f32) -> Self {
        let mut scheme = self.clone();

        scheme.background = fade_hex(&self.background, fade);
        scheme.surface = fade_hex(&self.surface, fade);
        scheme.surface_variant = fade_hex(&self.surface_variant, fade);
        scheme.border = fade_hex(&self.border, fade);

        scheme
    }
}

impl Default for ColourScheme {
    fn default() -> Self {
        Self::dark()
    }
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

    /// Replaces the current palette with a custom palette.
    pub fn with_custom_colours(colours: ColourScheme) -> Self {
        Self {
            mode: Theme::Custom,
            colours,
        }
    }

    /// Changes the active theme.
    pub fn set_theme(&mut self, mode: Theme) {
        *self = Self::with_theme(mode);
    }

    pub fn set_theme_with_image(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let image = ImageReader::open(path)?.decode()?.to_rgb8();

        let palette = get_palette(image.as_raw(), ColorFormat::Rgb, 10, 8)?;

        if palette.is_empty() {
            return Err("No colours could be extracted from the image".into());
        }

        let to_hex = |index: usize, fallback: &str| -> String {
            palette
                .get(index)
                .map(|colour| format!("#{:02X}{:02X}{:02X}", colour.r, colour.g, colour.b))
                .unwrap_or_else(|| fallback.to_owned())
        };

        let mut colours = ColourScheme::dark();

        colours.primary = to_hex(0, &colours.primary);
        colours.secondary = to_hex(1, &colours.secondary);
        colours.accent = to_hex(2, &colours.accent);

        colours.surface_variant = to_hex(3, &colours.surface_variant);
        colours.overlay = to_hex(4, &colours.overlay);
        colours.selected = colours.primary.clone();
        colours.border_focused = colours.primary.clone();
        colours.focus_ring = colours.primary.clone();

        Ok(Self {
            mode: Theme::Custom,
            colours,
        })
    }
}

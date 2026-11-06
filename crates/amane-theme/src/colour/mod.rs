pub mod alpha;
pub mod palette;
pub mod scheme;

pub use alpha::fade_hex;
pub use palette::extract_wallpaper_palette;
pub use scheme::ColourScheme;

impl ColourScheme {
    /// Returns a copy of this palette with adjusted surface opacity.
    pub fn faded(&self, opacity: f32) -> Self {
        let mut scheme = self.clone();

        scheme.background = fade_hex(&self.background, opacity);
        scheme.surface = fade_hex(&self.surface, opacity);
        scheme.surface_variant = fade_hex(&self.surface_variant, opacity);
        scheme.overlay = fade_hex(&self.overlay, opacity);

        scheme.border = fade_hex(&self.border, opacity);
        scheme.border_subtle = fade_hex(&self.border_subtle, opacity);
        scheme.border_focused = fade_hex(&self.border_focused, opacity);

        scheme.hover = fade_hex(&self.hover, opacity);
        scheme.pressed = fade_hex(&self.pressed, opacity);
        scheme.selected = fade_hex(&self.selected, opacity);

        scheme
    }
}

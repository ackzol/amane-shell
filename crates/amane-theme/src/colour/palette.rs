use std::{error::Error, path::Path};

use color_thief::{ColorFormat, get_palette};
use image::ImageReader;

use super::scheme::ColourScheme;

pub fn extract_wallpaper_palette(path: &Path) -> Result<ColourScheme, Box<dyn Error>> {
    let image = ImageReader::open(path)?.decode()?.to_rgb8();

    let palette = get_palette(image.as_raw(), ColorFormat::Rgb, 10, 8)?;

    if palette.is_empty() {
        return Err("No colours could be extracted from the image".into());
    }

    let mut colours = ColourScheme::dark();

    let to_hex = |index: usize, fallback: &str| {
        palette
            .get(index)
            .map(|colour| format!("#{:02X}{:02X}{:02X}", colour.r, colour.g, colour.b))
            .unwrap_or_else(|| fallback.to_owned())
    };

    colours.primary = to_hex(0, &colours.primary);
    colours.secondary = to_hex(1, &colours.secondary);
    colours.accent = to_hex(2, &colours.accent);

    colours.surface_variant = to_hex(3, &colours.surface_variant);

    colours.overlay = to_hex(4, &colours.overlay);

    colours.selected = colours.primary.clone();
    colours.border_focused = colours.primary.clone();
    colours.focus_ring = colours.primary.clone();

    Ok(colours)
}

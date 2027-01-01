
/// Applies an opacity multiplier to a hexadecimal colour.
///
/// Supports:
/// - #RRGGBB
/// - #RRGGBBAA
///
/// Returns the original value if the colour is invalid.
pub fn fade_hex(hex: &str, opacity: f32) -> String {
    let Some(value) = hex.strip_prefix('#') else {
        return hex.to_owned();
    };

    if !matches!(value.len(), 6 | 8) || !value.is_ascii() {
        return hex.to_owned();
    }

    if !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return hex.to_owned();
    }

    let rgb = &value[..6];

    let existing_alpha = if value.len() == 8 {
        u8::from_str_radix(&value[6..8], 16).unwrap_or(255)
    } else {
        255
    };

    let alpha = (existing_alpha as f32 * opacity.clamp(0.0, 1.0))
        .round() as u8;

    format!("#{}{:02X}", rgb.to_uppercase(), alpha)
}

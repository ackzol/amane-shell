
/// Represents a complete semantic colour palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColourScheme {
    // Brand colours
    pub primary: String,
    pub secondary: String,
    pub accent: String,

    // Background colours
    pub background: String,
    pub surface: String,
    pub surface_variant: String,
    pub overlay: String,

    // Text colours
    pub text: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub text_disabled: String,
    pub text_inverse: String,

    // Border colours
    pub border: String,
    pub border_subtle: String,
    pub border_focused: String,

    // Interactive states
    pub hover: String,
    pub pressed: String,
    pub selected: String,
    pub focus_ring: String,

    // Status colours
    pub success: String,
    pub warning: String,
    pub error: String,
    pub info: String,
}

impl ColourScheme {
    /// Creates the default dark colour palette.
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

    /// Creates the default light colour palette.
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
}

impl Default for ColourScheme {
    fn default() -> Self {
        Self::dark()
    }
}

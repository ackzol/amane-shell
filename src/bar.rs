use crate::{components::bar::left::LeftSection, theme::colour::ThemeMode};

use amane_panels::overlay::{Region, RegionMargin};

use amane::{
    Align, Center, Full, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Row, Color,
    Stack, Start, Vertical, Zone, children,
};

// =============================================================================
// Constants
// =============================================================================

const HEIGHT: f32 = 50.0;
const RADIUS: f32 = 8.0;

const MARGIN: Margin = Margin {
    top: 5,
    right: 15,
    bottom: 7,
    left: 15,
};

const PADDING: RegionMargin = RegionMargin::new(7.0, 16.0, 7.0, 16.0);

// =============================================================================
// Glass Theme
// =============================================================================

const GLASS_SHADER: &str = "/home/part/Program-Files/amane/src/theme/shader/glass.wgsl";

const GLASS_VALUES: [[f32; 4]; 7] = [
    [0.075, 0.085, 0.105, 0.76],
    [0.20, 0.23, 0.28, 0.65],
    [0.75, 0.82, 0.95, 0.075],
    [0.85, 0.90, 1.00, 0.11],
    [0.48, 0.56, 0.70, 0.12],
    [0.055, 0.018, 0.0, 0.0],
    [1.4, 0.35, 0.12, 8.0],
];

// =============================================================================
// Geometry
// =============================================================================

pub const BAR_POSITION: Region = Region::new(15.0, 5.0, 1890.0, HEIGHT);

// =============================================================================
// Bar
// =============================================================================

/// Main desktop panel.
pub struct Bar;

impl Bar {
    #[inline]
    pub const fn new() -> Self {
        Self
    }

    /// Height reserved by the panel.
    #[inline]
    pub const fn reserved(&self) -> f32 {
        HEIGHT
    }

    /// Panel content region in monitor coordinates.
    #[inline]
    pub fn region(&self) -> Region {
        BAR_POSITION.inset(PADDING)
    }

    // =========================================================================
    // Appearance
    // =========================================================================

    /// Creates the themed glass background.
    fn background() -> Rectangle {
        let theme = ThemeMode::new();

        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .radius(RADIUS)
            .fill(Color::TRANSPARENT)
            .shader(GLASS_SHADER)
            .shader_values(GLASS_VALUES.to_vec())
            .opacity(0.5)
    }

    /// Creates a horizontally aligned bar section.
    fn section(content: Row, horizontal: impl Into<Align>) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(horizontal, Center)
            .child(content)
    }

    /// Creates the padded content surface.
    fn content(content: Row) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(Padding {
                top: PADDING.top,
                right: PADDING.right,
                bottom: PADDING.bottom,
                left: PADDING.left,
            })
            .child(content)
    }

    // =========================================================================
    // Composition
    // =========================================================================

    fn layout(monitor: &Monitor) -> Stack {
        let left = Self::section(LeftSection::new().view(monitor), Start);

        let sections = Row::new(children![left,]);

        Stack::new(children![Self::background(), Self::content(sections),])
    }

    // =========================================================================
    // Window
    // =========================================================================

    /// Builds the top layer-shell panel.
    pub fn view(&self, monitor: &Monitor) -> LayerWindow {
        LayerWindow::new()
            .width(Full)
            .height(HEIGHT)
            .anchor_vertical(Vertical::Top)
            .margin(MARGIN)
            .layer(Layer::Top)
            .space(Zone::Reserve)
            .child(Self::layout(monitor))
    }
}

// =============================================================================
// Default
// =============================================================================

impl Default for Bar {
    fn default() -> Self {
        Self::new()
    }
}

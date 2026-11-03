use crate::components::bar::left::LeftSection;
use crate::overlay::{Region, RegionMargin};

use amane::{
    Align, Center, Full, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Row,
    Stack, Start, Vertical, Zone, children,
};

// -----------------------------------------------------------------------------
// Configuration
// -----------------------------------------------------------------------------

const BAR_HEIGHT: f32 = 50.0;
const BAR_RADIUS: f32 = 8.0;

const BAR_PADDING: RegionMargin = RegionMargin::new(7.0, 16.0, 7.0, 16.0);

const BAR_MARGIN: Margin = Margin {
    top: 5,
    right: 15,
    bottom: 7,
    left: 15,
};

const SHADER_PATH: &str = "/home/soloz35/.config/amane/src/theme/shader/glass.wgsl";

// -----------------------------------------------------------------------------
// Glass shader configuration
// -----------------------------------------------------------------------------

const GLASS_SHADER_VALUES: [[f32; 4]; 7] = [
    [0.075, 0.085, 0.105, 0.76], // 0: Background tint
    [0.20, 0.23, 0.28, 0.65],    // 1: Fresnel
    [0.75, 0.82, 0.95, 0.075],   // 2: Reflection
    [0.85, 0.90, 1.00, 0.11],    // 3: Highlight
    [0.48, 0.56, 0.70, 0.12],    // 4: Edge
    [0.055, 0.018, 0.0, 0.0],    // 5: Radius / edge width
    [1.4, 0.35, 0.12, 8.0],      // 6: Reflection animation
];

// -----------------------------------------------------------------------------
// Bar geometry
// -----------------------------------------------------------------------------

pub const BAR_POSITION: Region = Region::new(15.0, 5.0, 1890.0, BAR_HEIGHT);

// -----------------------------------------------------------------------------
// Bar
// -----------------------------------------------------------------------------

pub struct Bar;

impl Bar {
    /// Creates a new bar instance.
    pub const fn new() -> Self {
        Self
    }

    /// Returns the height reserved by the bar.
    pub const fn reserved(&self) -> f32 {
        BAR_HEIGHT
    }

    /// Returns the expected outer bounds in monitor coordinates.
    pub fn region(&self) -> Region {
        BAR_POSITION.inset(BAR_PADDING)
    }

    // -------------------------------------------------------------------------
    // Visual components
    // -------------------------------------------------------------------------

    /// Creates the glass background.
    fn background() -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .radius(BAR_RADIUS)
            .shader(SHADER_PATH)
            .shader_values(GLASS_SHADER_VALUES.to_vec())
    }

    /// Creates a section that fills its available space.
    fn section(content: Row, horizontal: impl Into<Align>) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(horizontal, Center)
            .child(content)
    }

    /// Creates the padded content container.
    fn content(content: Row) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(Padding {
                top: BAR_PADDING.top,
                right: BAR_PADDING.right,
                bottom: BAR_PADDING.bottom,
                left: BAR_PADDING.left,
            })
            .child(content)
    }

    // -------------------------------------------------------------------------
    // Layout
    // -------------------------------------------------------------------------

    /// Creates the complete bar layout.
    fn surface(monitor: &Monitor) -> Stack {
        let left = Self::section(LeftSection::new().view(monitor), Start);

        let content = Row::new(children![left,]);

        Stack::new(children![Self::background(), Self::content(content),])
    }

    // -------------------------------------------------------------------------
    // Window
    // -------------------------------------------------------------------------

    /// Creates the complete bar layer window.
    pub fn view(&self, monitor: &Monitor) -> LayerWindow {
        LayerWindow::new()
            .width(Full)
            .height(BAR_HEIGHT)
            .anchor_vertical(Vertical::Top)
            .margin(BAR_MARGIN)
            .layer(Layer::Top)
            .space(Zone::Reserve)
            .child(Self::surface(monitor))
    }
}

// -----------------------------------------------------------------------------
// Default
// -----------------------------------------------------------------------------

impl Default for Bar {
    fn default() -> Self {
        Self::new()
    }
}

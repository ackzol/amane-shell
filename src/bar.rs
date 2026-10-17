use crate::components::bar::{left::LeftSection};
use crate::overlay::{Region, RegionMargin};
use crate::theme::colour::ThemeMode;

use amane::{
    Align, Center, Full, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Row,
    Stack, Start, Vertical, Zone, children,
};

const BAR_HEIGHT: f32 = 50.0;
const BAR_RADIUS: f32 = 8.0;

const BAR_PADDING: RegionMargin = RegionMargin::new(7.0, 16.0, 7.0, 16.0);

const BAR_MARGIN: Margin = Margin {
    top: 5,
    right: 15,
    bottom: 7,
    left: 15,
};

pub const BAR_POSITION: Region = Region::new(15.0, 5.0, 1890.0, BAR_HEIGHT);

pub struct Bar;

impl Bar {
    /// Creates a new bar.
    pub const fn new() -> Self {
        Self
    }

    /// Height reserved by the bar.
    pub const fn reserved(&self) -> f32 {
        BAR_HEIGHT
    }

    /// Expected outer bounds of the bar in monitor coordinates.
    pub fn region(&self) -> Region {
        BAR_POSITION.inset(BAR_PADDING)
    }

    /// Builds a section filling its parent.
    fn section(&self, content: Row, align: impl Into<Align>) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(align, Center)
            .child(content)
    }

    /// Builds the background layer.
    fn background(&self, theme: &ThemeMode) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .radius(BAR_RADIUS)
            .fill(theme.colours.background.as_str())
    }

    /// Builds the padded content layer.
    fn content(&self, content: Row) -> Rectangle {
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

    /// Builds the complete bar surface.
    fn surface(&self, monitor: &Monitor, theme: &ThemeMode) -> Stack {
        let content = Row::new(children![
            self.section(LeftSection::new().view(monitor), Start),
        ]);

        Stack::new(children![
            self.background(theme),
            self.content(content),
        ])
    }

    /// Builds the complete bar window.
    pub fn view(&self, monitor: &Monitor) -> LayerWindow {
        let theme = ThemeMode::new();

        LayerWindow::new()
            .width(Full)
            .height(BAR_HEIGHT)
            .space(Zone::Reserve)
            .layer(Layer::Top)
            .anchor_vertical(Vertical::Top)
            .margin(BAR_MARGIN)
            .child(self.surface(monitor, &theme))
    }
}

impl Default for Bar {
    fn default() -> Self {
        Self::new()
    }
}
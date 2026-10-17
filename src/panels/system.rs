use amane::{
    Horizontal, Keyboard, Layer, LayerWindow, Margin, Monitor, Parent, Rectangle, Service,
    Vertical, Zone,
};
use std::time::Duration;

use crate::components::bar::left::{LeftSection, LeftWidget};
use crate::overlay::{Placement, Region};
use crate::theme::colour::ThemeMode;

const PANEL_WIDTH: f32 = 370.0;
const PANEL_HEIGHT: f32 = 450.0;
const PANEL_RADIUS: f32 = 24.0;
const PANEL_GAP: f32 = 8.0;

// TODO: Replace these fixed dimensions with the actual monitor dimensions.
const SCREEN_WIDTH: f32 = 1920.0;
const SCREEN_HEIGHT: f32 = 1080.0;

pub struct System;

impl System {
    pub const fn new() -> Self {
        Self
    }

    fn screen_region(&self) -> Region {
        Region::new(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT)
    }

    fn system_region(&self) -> Region {
        LeftSection::new().position(crate::bar::Bar::new().region(), LeftWidget::System)
    }

    fn position(&self) -> Region {
        Placement::position(
            self.system_region(),
            self.screen_region(),
            PANEL_WIDTH,
            PANEL_HEIGHT,
            PANEL_GAP,
        )
        .region()
    }

    fn background(&self, theme: &ThemeMode) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .radius(PANEL_RADIUS)
            .fill(theme.colours.background.as_str())
            .border(1.0, theme.colours.border.as_str())
    }

    pub fn view(&self, _monitor: &Monitor) -> LayerWindow {
        // Check visibility before performing other layout calculations.
        let visible = crate::components::bar::system::System::is_open();

        if !visible {
            return LayerWindow::new()
                .width(1.0)
                .height(1.0)
                .layer(Layer::Overlay)
                .visible(false);
        }

        let theme = ThemeMode::new();
        let position = self.position();

        LayerWindow::new()
            .width(position.width)
            .height(position.height)
            .layer(Layer::Overlay)
            .anchor_horizontal(Horizontal::Left)
            .anchor_vertical(Vertical::Top)
            .margin(Margin {
                top: position.y.round() as i32,
                right: 0,
                bottom: 0,
                left: position.x.round() as i32,
            })
            .space(Zone::Respect)
            .keyboard(Keyboard::OnDemand)
            .visible(true)
            .click_through()
            .child(self.background(&theme))
    }
}

impl Service for System {
    fn new() -> Self {
        Self::new()
    }

    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}

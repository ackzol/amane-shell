use amane::{
    Column, Horizontal, Keyboard, Layer, LayerWindow, Margin, Monitor,
    Rectangle, Vertical, Widget, Zone,
};

use crate::overlay::{Placement, Region, RegionMargin};
use crate::theme::colour::ThemeMode;

const PANEL_RADIUS: f32 = 24.0;
const PANEL_WIDTH: f32 = 360.0;
const PANEL_HEIGHT: f32 = 420.0;

pub struct Panel;

pub struct PanelConfig {
    pub id: String,
    pub width: f32,
    pub height: f32,
    pub anchor: Region,
    pub visible: bool,
    pub margin: RegionMargin,
}

impl PanelConfig {
    pub fn new() -> Self {
        Self {
            id: "system-panel".to_string(),
            width: PANEL_WIDTH,
            height: PANEL_HEIGHT,
            anchor: Region::new(202.0, 12.5, 35.0, 35.0),
            visible: true,
            margin: RegionMargin {
                top: 5.0,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            },
        }
    }
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self::new()
    }
}

pub trait PanelBehavior {
    fn id(&self) -> &str;
    fn size(&self) -> (f32, f32);
    fn is_visible(&self) -> bool;
}

impl PanelBehavior for PanelConfig {
    fn id(&self) -> &str {
        &self.id
    }

    fn size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn is_visible(&self) -> bool {
        self.visible
    }
}

impl Panel {
    pub fn new() -> Self {
        Self
    }

    // Customize the configuration through a closure.
    pub fn configure<F>(callback: F) -> PanelConfig
    where
        F: FnOnce(&mut PanelConfig),
    {
        let mut config = PanelConfig::default();
        callback(&mut config);
        config
    }

    // Customize the panel ID through a closure.
    pub fn id<F>(callback: F) -> String
    where
        F: FnOnce(&str) -> String,
    {
        callback("system-panel")
    }

    pub fn with_size(width: f32, height: f32) -> (f32, f32) {
        (width, height)
    }

    pub fn with_anchor(anchor: Region) -> Region {
        anchor
    }

    pub fn position(
        anchor: Region,
        monitor: &Monitor,
        width: f32,
        height: f32,
        margin: RegionMargin,
    ) -> Region {
        Placement::position(
            anchor,
            Region::new(
                0.0,
                0.0,
                monitor.width as f32,
                monitor.height as f32,
            ),
            width,
            height,
            margin,
        )
        .region()
    }

    fn background(
        content: Column,
        width: f32,
        height: f32,
    ) -> Rectangle {
        Rectangle::new()
            .width(width)
            .height(height)
            .radius(PANEL_RADIUS)
            .fill(ThemeMode::new().colours.background.as_str())
            .border(1.0, "rgba(255, 255, 255, 0.16)")
            .child(content)
    }

    // Only one parameter: monitor.
    pub fn view(monitor: &Monitor) -> LayerWindow {
        let config = Self::configure(|config| {
            config.id = Self::id(|id| id.to_string());
            config.width = PANEL_WIDTH;
            config.height = PANEL_HEIGHT;
            config.visible = true;
        });

        if !config.visible {
            return LayerWindow::new()
                .width(1.0)
                .height(1.0)
                .layer(Layer::Overlay)
                .visible(false)
                .child(
                    Rectangle::new()
                        .width(1.0)
                        .height(1.0),
                );
        }

        let position = Self::position(
            config.anchor,
            monitor,
            config.width,
            config.height,
            config.margin,
        );

        // Add your panel widgets here.
        let widgets: Vec<Box<dyn Widget>> = Vec::new();
        let content = Column::new(widgets);

        let background = Self::background(
            content,
            position.width,
            position.height,
        );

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
            .child(background)
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}
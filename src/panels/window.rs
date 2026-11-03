use amane::{
    Color, Full, Horizontal, Layer, LayerWindow, Margin, Monitor, Parent, Rectangle, Service,
    Vertical, Zone,
};

use crate::overlay::{Region, RegionMargin};

use super::Panels;

impl Panels {
    /// Creates an initially hidden layer window.
    pub fn hidden(namespace: &'static str) -> LayerWindow {
        LayerWindow::new()
            .width(1.0)
            .height(1.0)
            .layer(Layer::Overlay)
            .space(Zone::Ignore)
            .namespace(namespace)
            .visible(false)
            .child(Rectangle::new().width(Parent).height(Parent))
    }

    /// Creates a transparent click-catcher layer.
    ///
    /// The catcher is visible only while a panel is open.
    /// Clicking outside the panel closes the active panel.
    pub fn catcher(monitor: &Monitor) -> LayerWindow {
        let active_panel = {
            let panels = Self::read();

            let selected = panels
                .open
                .get(&panels.id)
                .copied()
                .unwrap_or(false)
                .then_some(panels.id)
                .filter(|&id| Self::is_visible_on(&panels, id, monitor));

            selected.or_else(|| {
                panels.open.iter().find_map(|(&id, &is_open)| {
                    (is_open && Self::is_visible_on(&panels, id, monitor)).then_some(id)
                })
            })
        };

        let Some(panel_id) = active_panel else {
            return Self::hidden("amane-catcher");
        };

        LayerWindow::new()
            .width(Full)
            .height(Full)
            .layer(Layer::Top)
            .space(Zone::Respect)
            .namespace("amane-catcher")
            .visible(true)
            .child(
                Rectangle::new()
                    .width(Parent)
                    .height(Parent)
                    .fill(Color::TRANSPARENT)
                    .on_click(move |_| Self::close(panel_id)),
            )
    }

    /// Creates a positioned panel layer window.
    pub fn window(
        anchor: Region,
        size: (f32, f32),
        namespace: &'static str,
        monitor: &Monitor,
        margin: RegionMargin,
    ) -> LayerWindow {
        let position = Self::position(anchor, monitor, size.0, size.1, margin);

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
            .namespace(namespace)
            .visible(true)
    }
}

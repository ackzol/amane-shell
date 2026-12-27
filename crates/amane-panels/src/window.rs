use amane::{
    Color, Full, Horizontal, Layer, LayerWindow, Margin, Monitor, Parent, Rectangle, Service,
    Vertical, Zone,
};

use crate::overlay::{Region, RegionMargin};

use super::{Panels, state::PanelStatus, motion::AnimationFrame};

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

    /// Creates a transparent click-catcher for the active panel.
    ///
    /// The catcher remains active while an exit animation is running.

    pub fn catcher(monitor: &Monitor) -> LayerWindow {
        let active_panel = {
            let panels = Self::read();

            let is_active = |id: &str| {
                let Some(panel) = panels.panels.get(id) else {
                    return false;
                };

                let matches_monitor = panel
                    .monitor
                    .as_ref()
                    .is_none_or(|name| name == &monitor.name);

                if !matches_monitor {
                    return false;
                }

                let is_exiting = panels
                    .motions
                    .get(id)
                    .is_some_and(|motion| motion.is_exiting() && !motion.is_finished());

                panel.status == PanelStatus::Open || is_exiting
            };

            // Prefer the explicitly active panel.
            panels
                .active_id
                .as_deref()
                .filter(|id| is_active(id))
                .map(str::to_owned)
                .or_else(|| {
                    // Otherwise, find another panel that is still exiting.
                    panels
                        .motions
                        .iter()
                        .find(|(id, motion)| {
                            motion.is_exiting() && !motion.is_finished() && is_active(id.as_str())
                        })
                        .map(|(id, _)| id.clone())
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
                    .on_click(move |_| {
                        Self::close(panel_id.as_str());
                    }),
            )
    }

    /// Creates a positioned panel layer window.
    pub fn window(
        anchor: Region,
        size: (f32, f32),
        namespace: &'static str,
        monitor: &Monitor,
        margin: RegionMargin,
        _frame: AnimationFrame,
    ) -> LayerWindow {
        let position = Self::position(anchor, monitor, size.0, size.1, margin);

        LayerWindow::new()
            .width(size.0)
            .height(size.1)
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

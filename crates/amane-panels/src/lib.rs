mod actions;
pub mod animation;
pub mod animations;
pub mod overlay;
pub mod position;
mod state;
mod window;

#[cfg(test)]
mod tests;

pub use animation::PanelAnimationConfig;
pub use animations::AnimationPreset;
pub use state::Panels;

/// Common interface for Amane panels.
pub trait Panel {
    /// Unique panel identifier.
    fn id(&self) -> usize;

    /// Panel name.
    fn name(&self) -> &'static str;

    /// Returns whether the panel is open.
    fn is_open(&self) -> bool {
        Panels::is_open(self.id())
    }

    /// Shows the panel on the specified monitor.
    fn show(&self, monitor: &amane::Monitor) {
        Panels::show(self.id(), &monitor.name);
    }

    /// Closes the panel.
    fn close(&self) {
        Panels::close(self.id());
    }

    /// Toggles the panel visibility.
    fn toggle(&self, monitor: &amane::Monitor) {
        Panels::toggle(self.id(), &monitor.name);
    }

    /// Checks whether the panel is shown on a monitor.
    fn shown(&self, monitor: &amane::Monitor) -> bool {
        Panels::shown(self.id(), monitor)
    }

    /// Handles panel IPC commands.
    fn ipc(args: &[String]) -> String
    where
        Self: Sized;

    /// Creates the panel window for a monitor.
    fn window(&self, monitor: &amane::Monitor) -> amane::LayerWindow;
}

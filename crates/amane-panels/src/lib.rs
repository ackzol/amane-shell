pub mod animations;
pub mod ipc;
pub mod lifecycle;
pub mod motion;
pub mod overlay;
pub mod position;
mod state;
mod window;

#[cfg(test)]
mod tests;

pub use animations::AnimationPreset;
pub use motion::PanelAnimationConfig;
pub use state::{ Panels, PanelDetails, PanelMemory, PanelState, PanelStatus};

use amane::{Monitor, Service};

pub trait Panel {
    /// Unique panel identifier.
    fn id(&self) -> String;

    /// Panel name.
    fn name(&self) -> &'static str;

    /// Returns whether the panel is open.
    fn is_open(&self) -> bool {
        Panels::is_open(self.id().as_str())
    }

    /// Shows the panel on the specified monitor.
    fn show(&self, monitor: &str) {
        Panels::show(self.id().as_str(), monitor);
    }

    fn shown(&self, monitor: &str) -> bool {
        Panels::shown(self.id(), monitor) 
    }

    /// Closes the panel.
    fn close(&self) {
        Panels::close(self.id().as_str());
    }

    /// Toggles the panel visibility.
    fn toggle(&self, monitor: &str) {
        Panels::toggle(self.id().as_str(), monitor);
    }

    /// Handles panel IPC commands.
    fn ipc(args: &[String]) -> String
    where
        Self: Sized;

    /// Creates the panel window for a monitor.
    fn window(&self, monitor: &amane::Monitor) -> amane::LayerWindow;
}

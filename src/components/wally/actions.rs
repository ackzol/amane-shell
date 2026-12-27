
use amane::Monitor;
use amane_panels::Panels;

use super::state::WallX;

impl WallX {
    /// Toggle the WallX panel on the specified monitor.
    pub fn toggle(&self, monitor: &Monitor, _: &[String]) -> String {
        Panels::toggle(self.id.as_str(), monitor.name.as_str());

        if self.is_shown(monitor) {
            "opened".into()
        } else {
            "closed".into()
        }
    }

    /// Check whether this panel is currently active and open.
    pub fn is_open(&self) -> bool {
        Panels::is_open(self.id.as_str())
    }

    
    /// Open the panel on the specified monitor.
    pub fn show(&self, monitor: &Monitor) {
        Panels::show(self.id.as_str(), monitor.name.as_str());
    }

    pub fn is_shown(&self, monitor: &Monitor) -> bool {
        Panels::shown(self.id.clone(), monitor.name.as_str())
    }

    /// Close this panel.
    pub fn close(&self) {
        if self.is_open() {
            Panels::close(self.id.as_str());
        }
    }
}

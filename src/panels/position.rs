use amane::Monitor;

use crate::overlay::{Placement, Region, RegionMargin};

use super::Panels;

impl Panels {
    /// Calculates a panel position relative to its monitor.
    pub fn position(
        anchor: Region,
        monitor: &Monitor,
        width: f32,
        height: f32,
        margin: RegionMargin,
    ) -> Region {
        let bounds = Region::new(0.0, 0.0, monitor.width as f32, monitor.height as f32);

        Placement::position(anchor, bounds, width, height, margin).region()
    }
}

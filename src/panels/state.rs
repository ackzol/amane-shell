
use std::{
    collections::HashMap,
    time::Duration,
};

use amane::{Monitor, Service};

use super::animation::{PanelAnimation, PanelAnimationConfig};

/// Interval between panel service updates.
const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

/// Centralized runtime state for Amane panels.
pub struct Panels {
    /// Currently active panel identifier.
    pub(super) id: usize,

    /// Tracks the visibility state of individual panels.
    pub(super) open: HashMap<usize, bool>,

    /// Output currently associated with the panels.
    pub(super) monitor: Option<String>,

    /// Currently armed panel operation.
    pub(super) armed: Option<&'static str>,

    /// Incremented whenever panel state changes.
    pub(super) generation: u64,

    /// Active animation instances indexed by panel ID.
    pub(super) motions: HashMap<usize, PanelAnimation>,

    /// Animation configurations indexed by panel ID.
    pub(super) animation_configs:
        HashMap<usize, PanelAnimationConfig>,

    /// Name of the primary display output.
    pub(super) primary_output: Option<String>,
}

impl Service for Panels {
    fn new() -> Self {
        Self {
            id: 0,
            open: HashMap::new(),
            monitor: None,
            armed: None,
            generation: 0,
            motions: HashMap::new(),
            animation_configs: HashMap::new(),
            primary_output: None,
        }
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

impl Panels {
    // ---------------------------------------------------------
    // State Queries
    // ---------------------------------------------------------

    /// Returns whether a panel is currently open.
    pub fn is_open(id: usize) -> bool {
        Self::read()
            .open
            .get(&id)
            .copied()
            .unwrap_or(false)
    }

    /// Returns whether a panel should be rendered on a monitor.
    pub fn shown(id: usize, monitor: &Monitor) -> bool {
        let panels = Self::read();

        Self::is_visible_on(&panels, id, monitor)
    }

    /// Returns the current state generation.
    pub fn generation() -> u64 {
        Self::read().generation
    }

    // ---------------------------------------------------------
    // Display Management
    // ---------------------------------------------------------

    /// Returns the primary output name.
    pub fn primary_output() -> Option<String> {
        Self::read().primary_output.clone()
    }

    /// Updates the primary output.
    pub fn set_primary_output(name: String) {
        Self::write().primary_output = Some(name);
    }

    // ---------------------------------------------------------
    // Visibility
    // ---------------------------------------------------------

    /// Determines whether a panel is visible on a specific output.
    pub(super) fn is_visible_on(
        panels: &Self,
        id: usize,
        monitor: &Monitor,
    ) -> bool {
        let is_open = panels
            .open
            .get(&id)
            .copied()
            .unwrap_or(false);

        let is_exiting = panels
            .motions
            .get(&id)
            .is_some_and(|motion| {
                motion.is_exiting() && !motion.is_finished()
            });

        let matches_monitor = panels
            .monitor
            .as_ref()
            .is_none_or(|name| name == &monitor.name);

        (is_open || is_exiting) && matches_monitor
    }
}

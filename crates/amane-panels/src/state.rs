use std::{collections::HashMap, time::Duration};

use super::motion::{AnimationDirection, PanelAnimation, PanelAnimationConfig};
use amane::Service;
use amane_core::logging;
use rand::distr::{Alphanumeric, SampleString};

/// Interval between panel service updates.
const SERVICE_INTERVAL: Duration = Duration::from_millis(3600);

// ---------------------------------------------------------
// Panel State Types
// ---------------------------------------------------------

/// Visibility state of a panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelStatus {
    Open,
    Close,
}

/// Memory lifecycle state of a panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelMemory {
    Dropped,
    NotDropped,
}

// ---------------------------------------------------------
// Individual Panel State
// ---------------------------------------------------------

/// Runtime state belonging to an individual panel.
#[derive(Debug, Clone)]
pub struct PanelState {
    /// Unique panel identifier.
    pub id: String,

    /// Registered panel name.
    pub name: String,

    /// Current visibility status.
    pub status: PanelStatus,

    /// Monitor associated with the panel.
    pub monitor: Option<String>,

    /// Independent runtime version.
    pub version: u64,

    /// Memory lifecycle state.
    pub memory: PanelMemory,
}

// ---------------------------------------------------------
// Panel Runtime Details
// ---------------------------------------------------------

/// Snapshot of an individual panel's runtime information.
#[derive(Debug, Clone)]
pub struct PanelDetails {
    pub id: String,
    pub name: String,
    pub status: PanelStatus,
    pub monitor: Option<String>,
    pub version: u64,
    pub memory: PanelMemory,
    pub is_exiting: bool,
    pub is_open: bool,
    pub has_animation: bool,
    pub has_animation_config: bool,
}

// ---------------------------------------------------------
// Panel Runtime State
// ---------------------------------------------------------

/// Centralized runtime state for Amane panels.
///
/// Maintains an independent state for every registered panel.
pub struct Panels {
    /// Identifier of the currently active panel.
    pub(super) active_id: Option<String>,

    /// Registered panels indexed by their identifiers.
    pub(super) panels: HashMap<String, PanelState>,

    /// Active animations indexed by panel identifier.
    pub(super) motions: HashMap<String, PanelAnimation>,

    /// Animation configurations indexed by panel identifier.
    pub(super) animation_configs: HashMap<String, PanelAnimationConfig>,

    /// Configured primary output.
    pub(super) primary_output: Option<String>,
}

// ---------------------------------------------------------
// Service
// ---------------------------------------------------------

impl Service for Panels {
    fn new() -> Self {
        Self {
            active_id: None,
            panels: HashMap::new(),
            motions: HashMap::new(),
            animation_configs: HashMap::new(),
            primary_output: None,
        }
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

// ---------------------------------------------------------
// Panel State Management
// ---------------------------------------------------------

impl Panels {
    // -----------------------------------------------------
    // Identifier
    // -----------------------------------------------------

    /// Generates a random panel identifier.
    #[allow(non_snake_case)]
    pub fn GenerateId() -> String {
        let mut rng = rand::rng();
        Alphanumeric.sample_string(&mut rng, 12)
    }

    // -----------------------------------------------------
    // Registration
    // -----------------------------------------------------

    /// Registers a panel if it does not already exist.
    pub fn register(id: String, name: String) {
        let mut panels = Self::write();

        panels.panels.entry(id.clone()).or_insert(PanelState {
            id,
            name,
            status: PanelStatus::Close,
            monitor: None,
            version: 0,
            memory: PanelMemory::Dropped,
        });
    }

    /// Unregisters a panel and removes its runtime data.
    pub fn unregister(id: &str) {
        let mut panels = Self::write();

        panels.panels.remove(id);
        panels.motions.remove(id);
        panels.animation_configs.remove(id);

        if panels.active_id.as_deref() == Some(id) {
            panels.active_id = None;
        }
    }

    // -----------------------------------------------------
    // Version Management
    // -----------------------------------------------------

    /// Returns the runtime version of a specific panel.
    pub fn version(id: &str) -> u64 {
        Self::read()
            .panels
            .get(id)
            .map(|panel| panel.version)
            .unwrap_or(0)
    }

    /// Increments the runtime version of a specific panel.
    pub fn increment_version(id: &str) -> u64 {
        let mut panels = Self::write();

        let Some(panel) = panels.panels.get_mut(id) else {
            return 0;
        };

        panel.version = panel.version.wrapping_add(1);
        panel.version
    }

    // -----------------------------------------------------
    // State Queries
    // -----------------------------------------------------

    /// Returns whether a specific panel is open.
    pub fn is_open(id: &str) -> bool {
        Self::read()
            .panels
            .get(id)
            .is_some_and(|panel| panel.status == PanelStatus::Open)
    }

    /// Returns whether a panel is visible on a monitor.
    pub fn shown(id: String, monitor: &str) -> bool {
        let panels = Self::read();

        Self::is_visible_on(&panels, id.as_str(), monitor)
    }

    /// Returns the currently active panel identifier.
    pub fn active_id() -> Option<String> {
        Self::read().active_id.clone()
    }

    /// Returns the monitor associated with the active panel.
    pub fn active_monitor() -> Option<String> {
        let panels = Self::read();

        let id = panels.active_id.as_ref()?;

        panels.panels.get(id)?.monitor.clone()
    }

    // -----------------------------------------------------
    // Panel Details
    // -----------------------------------------------------

    /// Returns details for the active panel.
    pub fn active_details() -> Option<PanelDetails> {
        let panels = Self::read();

        let id = panels.active_id.as_deref()?;

        Self::details_from(&panels, id)
    }

    /// Returns details for a specific panel.
    pub fn details(id: &str) -> Option<PanelDetails> {
        let panels = Self::read();

        Self::details_from(&panels, id)
    }

    /// Builds a panel details snapshot from an existing state.
    fn details_from(panels: &Self, id: &str) -> Option<PanelDetails> {
        let panel = panels.panels.get(id)?;

        let is_open = panel.status == PanelStatus::Open;

        let is_exiting = panels
            .motions
            .get(id)
            .is_some_and(|motion| motion.is_exiting() && !motion.is_finished());

        let has_animation = panels
            .motions
            .get(id)
            .is_some_and(|motion| !motion.is_finished());

        let has_animation_config = panels.animation_configs.contains_key(id);

        Some(PanelDetails {
            id: panel.id.clone(),
            name: panel.name.clone(),
            status: panel.status,
            monitor: panel.monitor.clone(),
            version: panel.version,
            memory: panel.memory,
            is_exiting,
            is_open,
            has_animation,
            has_animation_config,
        })
    }

    /// Returns details for all registered panels.
    pub fn list() -> Vec<PanelDetails> {
        let panels = Self::read();

        let mut details: Vec<_> = panels
            .panels
            .keys()
            .filter_map(|id| Self::details_from(&panels, id))
            .collect();

        details.sort_by(|a, b| a.name.cmp(&b.name));

        details
    }

    // -----------------------------------------------------
    // Output Management
    // -----------------------------------------------------

    /// Returns the configured primary output.
    pub fn primary_output() -> Option<String> {
        Self::read().primary_output.clone()
    }

    /// Updates the primary output.
    pub fn set_primary_output(name: String) {
        Self::write().primary_output = Some(name);
    }

    // -----------------------------------------------------
    // Visibility
    // -----------------------------------------------------

    /// Determines whether a panel should be rendered on a monitor.
    pub(super) fn is_visible_on(
        panels: &Self,
        id: &str,
        monitor: &str,
    ) -> bool {
        let Some(panel) = panels.panels.get(id) else {
            return false;
        };
    
        if panel.monitor.as_deref() != Some(monitor) {
            return false;
        }
    
        match panel.status {
            PanelStatus::Open => true,
    
            PanelStatus::Close => {
                panels.motions.get(id).is_some_and(|motion| {
                    motion.direction == AnimationDirection::Out
                        && !motion.is_finished()
                })
            }
        }
    }
    
    // -----------------------------------------------------
    // IPC
    // -----------------------------------------------------

    /// Toggles a panel on the primary output.
    pub fn ipc_toggle(id: String) {
        let Some(monitor) = Self::primary_output() else {
            return;
        };

        Self::toggle(id.as_str(), monitor.as_str());
    }
}

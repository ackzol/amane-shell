use super::{Panels, motion::AnimationDirection};
use crate::state::{PanelMemory, PanelStatus};
use amane::Service;

impl Panels {
    // ---------------------------------------------------------
    // Internal State Management
    // ---------------------------------------------------------

    /// Advances the runtime version of a specific panel.
    pub(super) fn advance_version(panels: &mut Self, id: &str) {
        if let Some(panel) = panels.panels.get_mut(id) {
            panel.version = panel.version.wrapping_add(1);
        }
    }

    /// Starts a configured animation or reverses an active one.
    fn transition(panels: &mut Self, id: &str, direction: AnimationDirection) {
        if let Some(motion) = panels.motions.get_mut(id) {
            if !motion.is_finished() {
                if motion.direction != direction {
                    motion.reverse();
                }

                return;
            }
        }

        Self::start_configured_motion(panels, id, direction);
    }

    // ---------------------------------------------------------
    // Panel Lifecycle
    // ---------------------------------------------------------

    /// Activates a panel and starts its entrance animation.
    ///
    /// The previously active panel receives an exit animation.
    pub(super) fn activate(panels: &mut Self, id: &str, monitor: &str) {
        if !panels.panels.contains_key(id) {
            return;
        }

        let previously_active = panels.active_id.as_deref();

        let selection_changed = previously_active != Some(id);

        let previously_open = panels
            .panels
            .get(id)
            .is_some_and(|panel| panel.status == PanelStatus::Open);

        let monitor_changed = panels
            .panels
            .get(id)
            .and_then(|panel| panel.monitor.as_deref())
            != Some(monitor);

        // Start the previous panel's exit animation.
        if selection_changed {
            if let Some(previous_id) = previously_active {
                let previous_id = previous_id.to_owned();

                if let Some(previous) = panels.panels.get_mut(&previous_id) {
                    if previous.status == PanelStatus::Open {
                        previous.status = PanelStatus::Close;
                        previous.memory = PanelMemory::NotDropped;

                        Self::advance_version(panels, &previous_id);
                        Self::transition(panels, &previous_id, AnimationDirection::Out);
                    }
                }
            }
        }

        // Update the selected panel.
        if let Some(panel) = panels.panels.get_mut(id) {
            panel.monitor = Some(monitor.to_owned());
            panel.status = PanelStatus::Open;
            panel.memory = PanelMemory::NotDropped;
        }

        panels.active_id = Some(id.to_owned());

        // Start or reverse its entrance animation.
        if !previously_open || selection_changed {
            Self::transition(panels, id, AnimationDirection::In);
        }

        if !previously_open || selection_changed || monitor_changed {
            Self::advance_version(panels, id);
        }
    }

    /// Closes a specific panel and starts its exit animation.
    pub(super) fn close_panel(panels: &mut Self, id: &str) {
        let Some(panel) = panels.panels.get_mut(id) else {
            return;
        };

        if panel.status != PanelStatus::Open {
            return;
        }

        panel.status = PanelStatus::Close;
        panel.memory = PanelMemory::NotDropped;

        Self::advance_version(panels, id);
        Self::transition(panels, id, AnimationDirection::Out);

        if panels.active_id.as_deref() == Some(id) {
            panels.active_id = None;
        }
    }

    /// Closes the currently active panel.
    pub(super) fn close_all_state(panels: &mut Self) {
        let Some(id) = panels.active_id.take() else {
            return;
        };

        let Some(panel) = panels.panels.get_mut(&id) else {
            return;
        };

        if panel.status == PanelStatus::Close {
            return;
        }

        panel.status = PanelStatus::Close;
        panel.memory = PanelMemory::NotDropped;

        Self::advance_version(panels, &id);
        Self::transition(panels, &id, AnimationDirection::Out);
    }

    // ---------------------------------------------------------
    // Animation Completion
    // ---------------------------------------------------------

    /// Checks whether an inactive panel's exit animation has finished.
    ///
    /// Returns true when its temporary resources can be released.
    pub(super) fn finish_panel(&mut self, id: &str) -> bool {
        let is_open = self.panels
            .get(id)
            .is_some_and(|panel| panel.status == PanelStatus::Open);
    
        if is_open {
            return false;
        }
    
        let has_motion = self.motions.contains_key(id);
    
        let motion_finished = self.motions
            .get(id)
            .is_some_and(|motion| motion.is_finished());
    
        // Do not release resources while an exit animation is running.
        if has_motion && !motion_finished {
            return false;
        }
    
        // The panel is closed and has no unfinished animation.
        self.motions.remove(id);
    
        if let Some(panel) = self.panels.get_mut(id) {
            let was_not_dropped = panel.memory == PanelMemory::NotDropped;
            panel.memory = PanelMemory::Dropped;
            return was_not_dropped;
        }
    
        false
    }
    // ---------------------------------------------------------
    // Public Actions
    // ---------------------------------------------------------

    /// Opens a registered panel.
    pub fn show(id: &str, monitor: &str) {
        let mut panels = Self::write();

        Self::activate(&mut panels, id, monitor);
    }

    /// Toggles a registered panel's visibility.
    pub fn toggle(id: &str, monitor: &str) {
        let mut panels = Self::write();

        let is_open = panels
            .panels
            .get(id)
            .is_some_and(|panel| panel.status == PanelStatus::Open);

        if is_open {
            Self::close_panel(&mut panels, id);
        } else {
            Self::activate(&mut panels, id, monitor);
        }
    }

    /// Closes a specific panel.
    pub fn close(id: &str) {
        let mut panels = Self::write();

        Self::close_panel(&mut panels, id);
    }

    /// Closes the active panel.
    pub fn close_all() {
        let mut panels = Self::write();

        Self::close_all_state(&mut panels);
    }

    // ---------------------------------------------------------
    // Animation Configuration
    // ---------------------------------------------------------

    /// Updates the animation configuration for a panel.
    pub fn set_animation(id: &str, config: super::motion::PanelAnimationConfig) {
        let mut panels = Self::write();

        Self::configure_animation(&mut panels, id, config);
    }
}

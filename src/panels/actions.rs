use std::collections::HashMap;

use amane::Service;

use super::{
    Panels,
    animation::{AnimationDirection, PanelAnimationConfig},
};

impl Panels {

    
    // ---------------------------------------------------------
    // Internal State Management
    // ---------------------------------------------------------

    /// Advances the panel state generation.
    pub(super) fn advance_generation(panels: &mut Self) {
        panels.generation = panels.generation.wrapping_add(1);
    }

    /// Selects a panel and marks all other open panels for closing.
    ///
    /// Returns the identifiers of panels that need exit animations.
    pub(super) fn select_panel(open: &mut HashMap<usize, bool>, selected_id: usize) -> Vec<usize> {
        let mut closing = Vec::new();

        for (&id, is_open) in open.iter_mut() {
            if id != selected_id && *is_open {
                *is_open = false;
                closing.push(id);
            }
        }

        open.entry(selected_id).or_insert(false);

        closing
    }

    /// Starts a configured animation or reverses an active one.
    fn transition(panels: &mut Self, id: usize, direction: AnimationDirection) {
        if let Some(motion) = panels.motions.get_mut(&id) {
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

    /// Activates a panel and closes any other open panels.
    pub(super) fn activate(panels: &mut Self, id: usize, monitor: &str) {
        let previously_open = panels.open.get(&id).copied().unwrap_or(false);

        let selection_changed = panels.id != id;

        let monitor_changed = panels.monitor.as_deref() != Some(monitor);

        let closing = Self::select_panel(&mut panels.open, id);

        panels.id = id;
        panels.monitor = Some(monitor.to_owned());
        panels.armed = None;

        // Start exit animations for previously active panels.
        for panel_id in closing {
            Self::transition(panels, panel_id, AnimationDirection::Out);
        }

        // Activate the selected panel.
        if !previously_open {
            panels.open.insert(id, true);

            Self::transition(panels, id, AnimationDirection::In);
        }

        if !previously_open || selection_changed || monitor_changed {
            Self::advance_generation(panels);
        }
    }

    /// Closes a panel and starts its exit animation.
    pub(super) fn close_panel(panels: &mut Self, id: usize) {
        let was_open = panels.open.get(&id).copied().unwrap_or(false);

        if was_open {
            panels.open.insert(id, false);

            Self::transition(panels, id, AnimationDirection::Out);

            Self::advance_generation(panels);
        }

        if panels.id == id {
            panels.armed = None;
        }
    }

    /// Closes all currently open panels.
    pub(super) fn close_all_state(panels: &mut Self) {
        let open_ids: Vec<usize> = panels
            .open
            .iter()
            .filter_map(|(&id, &is_open)| is_open.then_some(id))
            .collect();

        if open_ids.is_empty() {
            panels.armed = None;
            return;
        }

        for id in open_ids {
            panels.open.insert(id, false);

            Self::transition(panels, id, AnimationDirection::Out);
        }

        panels.armed = None;

        Self::advance_generation(panels);
    }

    // ---------------------------------------------------------
    // Public Actions
    // ---------------------------------------------------------

    /// Opens a panel.
    pub fn show(id: usize, monitor: &str) {
        let mut panels = Self::write();

        Self::activate(&mut panels, id, monitor);
    }

    /// Toggles a panel's visibility.
    pub fn toggle(id: usize, monitor: &str) {
        let mut panels = Self::write();

        let is_open = panels.open.get(&id).copied().unwrap_or(false);

        if is_open {
            Self::close_panel(&mut panels, id);
        } else {
            Self::activate(&mut panels, id, monitor);
        }
    }

    /// Closes a specific panel.
    pub fn close(id: usize) {
        let mut panels = Self::write();

        Self::close_panel(&mut panels, id);
    }

    /// Closes every open panel.
    pub fn close_all() {
        let mut panels = Self::write();

        Self::close_all_state(&mut panels);
    }

    // ---------------------------------------------------------
    // IPC Actions
    // ---------------------------------------------------------

    /// Opens a panel on the primary output.
    pub fn ipc_show(id: usize) {
        let Some(monitor) = Self::primary_output() else {
            return;
        };

        Self::show(id, &monitor);
    }

    /// Toggles a panel on the primary output.
    pub fn ipc_toggle(id: usize) {
        let Some(monitor) = Self::primary_output() else {
            return;
        };

        Self::toggle(id, &monitor);
    }

    // ---------------------------------------------------------
    // Animation Configuration
    // ---------------------------------------------------------

    /// Updates the animation configuration for a panel.
    pub fn set_animation(id: usize, config: PanelAnimationConfig) {
        let mut panels = Self::write();

        Self::configure_animation(&mut panels, id, config);
    }
}

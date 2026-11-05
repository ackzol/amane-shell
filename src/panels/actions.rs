use std::collections::HashMap;

use amane::Service;

use super::{Panels, animation::AnimationDirection};

impl Panels {
    pub(super) fn advance_generation(panels: &mut Self) {
        panels.generation = panels.generation.wrapping_add(1);
    }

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

    /// Starts an animation or reverses an active animation.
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

    /// Activates a panel and closes any other open panels.
    pub(super) fn activate(panels: &mut Self, id: usize, monitor: &str) {
        let previously_open = panels.open.get(&id).copied().unwrap_or(false);

        let closing = Self::select_panel(&mut panels.open, id);

        let monitor_changed = panels.monitor != monitor;
        let selection_changed = panels.id != id;

        if monitor_changed {
            panels.monitor = monitor.to_owned();
        }

        panels.id = id;
        panels.armed = None;

        for panel_id in closing {
            Self::transition(panels, panel_id, AnimationDirection::Out);
        }

        if !previously_open {
            panels.open.insert(id, true);

            Self::transition(panels, id, AnimationDirection::In);
        }

        if !previously_open || monitor_changed || selection_changed {
            Self::advance_generation(panels);
        }
    }

    /// Closes a panel with an exit animation.
    pub(super) fn close_panel(panels: &mut Self, id: usize) {
        let changed = panels.open.get(&id).copied().unwrap_or(false);

        if changed {
            panels.open.insert(id, false);

            Self::transition(panels, id, AnimationDirection::Out);

            Self::advance_generation(panels);
        }

        if panels.id == id {
            panels.armed = None;
        }
    }

    /// Closes every currently open panel.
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

    pub fn show(id: usize, monitor: &str) {
        let mut panels = Self::write();

        Self::activate(&mut panels, id, monitor);
    }

    pub fn toggle(id: usize, monitor: &str) {
        let mut panels = Self::write();

        let is_open = panels.open.get(&id).copied().unwrap_or(false);

        if is_open {
            Self::close_panel(&mut panels, id);
        } else {
            Self::activate(&mut panels, id, monitor);
        }
    }

    pub fn close(id: usize) {
        let mut panels = Self::write();

        Self::close_panel(&mut panels, id);
    }

    pub fn close_all() {
        let mut panels = Self::write();

        Self::close_all_state(&mut panels);
    }

    pub fn ipc_show(id: usize) {
        let monitor = Self::focused_output();

        if monitor.is_empty() {
            return;
        }

        Self::show(id, &monitor);
    }

    pub fn ipc_toggle(id: usize) {
        let monitor = Self::focused_output();

        if monitor.is_empty() {
            return;
        }

        Self::toggle(id, &monitor);
    }

    pub fn set_animation(id: usize, config: super::animation::PanelAnimationConfig) {
        let mut panels = Self::write();

        Self::configure_animation(&mut panels, id, config);
    }
}

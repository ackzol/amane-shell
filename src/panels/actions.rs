/// src/panels/actions.rs
use super::Panels;
use amane::Service;
use std::collections::HashMap;

impl Panels {
    pub(super) fn advance_generation(panels: &mut Self) {
        panels.generation = panels.generation.wrapping_add(1);
    }

    pub(super) fn select_panel(open: &mut HashMap<usize, bool>, selected_id: usize) -> bool {
        let mut changed = false;

        for (&id, is_open) in open.iter_mut() {
            let should_open = id == selected_id;

            if *is_open != should_open {
                *is_open = should_open;
                changed = true;
            }
        }

        if !open.contains_key(&selected_id) {
            open.insert(selected_id, true);
            changed = true;
        }

        changed
    }

    pub(super) fn activate(panels: &mut Self, id: usize, monitor: &str) {
        let previous = panels.open.clone();
        let open_changed = Self::select_panel(&mut panels.open, id);

        let monitor_changed = panels.monitor != monitor;
        let selection_changed = panels.id != id;

        if monitor_changed {
            panels.monitor = monitor.to_owned();
        }

        panels.id = id;
        panels.armed = None;

        if open_changed {
            Self::sync_fades(panels, &previous);
        }

        if open_changed || monitor_changed || selection_changed {
            Self::advance_generation(panels);
        }
    }

    pub(super) fn close_panel(panels: &mut Self, id: usize) {
        let previous = panels.open.clone();
        let changed = panels.open.get(&id).copied().unwrap_or(false);

        if changed {
            panels.open.insert(id, false);
            Self::sync_fades(panels, &previous);
            Self::advance_generation(panels);
        }

        if panels.id == id {
            panels.armed = None;
        }
    }

    pub(super) fn close_all_state(panels: &mut Self) {
        let previous = panels.open.clone();
        let mut changed = false;

        for is_open in panels.open.values_mut() {
            if *is_open {
                *is_open = false;
                changed = true;
            }
        }

        if changed {
            Self::sync_fades(panels, &previous);
            Self::advance_generation(panels);
        }

        panels.armed = None;
    }

    pub fn show(id: usize, monitor: &str) {
        let mut panels = Self::write();
        Self::activate(&mut panels, id, monitor);
    }

    pub fn toggle(id: usize, monitor: &str) {
        let mut panels = Self::write();

        let is_currently_shown = panels.open.get(&id).copied().unwrap_or(false)
            && (panels.monitor.is_empty() || panels.monitor == monitor);

        if is_currently_shown {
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
        Self::show(id, &monitor);
    }

    pub fn ipc_toggle(id: usize) {
        let monitor = Self::focused_output();
        Self::toggle(id, &monitor);
    }
}

use super::*;
use amane::Service;
use std::collections::HashMap;

// -----------------------------------------------------------------------------
// Helpers
// -----------------------------------------------------------------------------

fn new_panels() -> Panels {
    <Panels as Service>::new()
}

// -----------------------------------------------------------------------------
// State Tests
// -----------------------------------------------------------------------------

#[test]
fn new_panels_has_default_state() {
    let panels = new_panels();

    assert_eq!(panels.id, 0);
    assert!(panels.open.is_empty());
    assert!(panels.monitor.is_empty());
    assert!(panels.armed.is_none());
    assert_eq!(panels.generation, 0);
    assert!(panels.fades.is_empty());
}

// -----------------------------------------------------------------------------
// Selection Tests
// -----------------------------------------------------------------------------

#[test]
fn select_panel_opens_requested_panel() {
    let mut open = HashMap::new();

    let changed = Panels::select_panel(&mut open, 1);

    assert!(changed);
    assert_eq!(open.get(&1), Some(&true));
}

#[test]
fn select_panel_closes_other_panels() {
    let mut open = HashMap::from([(1, true), (2, true), (3, false)]);

    let changed = Panels::select_panel(&mut open, 2);

    assert!(changed);
    assert_eq!(open.get(&1), Some(&false));
    assert_eq!(open.get(&2), Some(&true));
    assert_eq!(open.get(&3), Some(&false));
}

#[test]
fn selecting_active_panel_does_not_change_open_state() {
    let mut open = HashMap::from([(1, false), (2, true)]);

    let changed = Panels::select_panel(&mut open, 2);

    assert!(!changed);
    assert_eq!(open.get(&1), Some(&false));
    assert_eq!(open.get(&2), Some(&true));
}

// -----------------------------------------------------------------------------
// Activation Tests
// -----------------------------------------------------------------------------

#[test]
fn activate_sets_panel_and_monitor() {
    let mut panels = new_panels();
    panels.armed = Some("test");

    Panels::activate(&mut panels, 2, "DP-1");

    assert_eq!(panels.id, 2);
    assert_eq!(panels.open.get(&2), Some(&true));
    assert_eq!(panels.monitor, "DP-1");
    assert!(panels.armed.is_none());
    assert_eq!(panels.generation, 1);
}

#[test]
fn activate_another_panel_increments_generation() {
    let mut panels = new_panels();

    Panels::activate(&mut panels, 1, "DP-1");
    Panels::activate(&mut panels, 2, "DP-1");

    assert_eq!(panels.open.get(&1), Some(&false));
    assert_eq!(panels.open.get(&2), Some(&true));
    assert_eq!(panels.generation, 2);
}

#[test]
fn activate_on_another_monitor_increments_generation() {
    let mut panels = new_panels();

    Panels::activate(&mut panels, 1, "DP-1");
    Panels::activate(&mut panels, 1, "HDMI-A-1");

    assert_eq!(panels.monitor, "HDMI-A-1");
    assert_eq!(panels.generation, 2);
}

#[test]
fn activating_same_panel_and_monitor_does_not_increment_generation() {
    let mut panels = new_panels();

    Panels::activate(&mut panels, 1, "DP-1");
    Panels::activate(&mut panels, 1, "DP-1");

    assert_eq!(panels.generation, 1);
}

// -----------------------------------------------------------------------------
// Closing Tests
// -----------------------------------------------------------------------------

#[test]
fn closing_panel_preserves_other_panels() {
    let mut panels = new_panels();

    panels.open = HashMap::from([(1, true), (2, true)]);

    panels.id = 1;
    panels.armed = Some("test");

    Panels::close_panel(&mut panels, 1);

    assert_eq!(panels.open.get(&1), Some(&false));
    assert_eq!(panels.open.get(&2), Some(&true));
    assert!(panels.armed.is_none());
    assert_eq!(panels.generation, 1);
}

#[test]
fn closing_inactive_panel_does_not_increment_generation() {
    let mut panels = new_panels();

    panels.open.insert(1, false);

    Panels::close_panel(&mut panels, 1);

    assert_eq!(panels.generation, 0);
}

#[test]
fn close_all_closes_every_open_panel() {
    let mut panels = new_panels();

    panels.open = HashMap::from([(1, true), (2, true), (3, false)]);

    panels.armed = Some("test");

    Panels::close_all_state(&mut panels);

    assert!(panels.open.values().all(|is_open| !is_open));
    assert!(panels.armed.is_none());
    assert_eq!(panels.generation, 1);
}

#[test]
fn close_all_without_open_panels_does_not_increment_generation() {
    let mut panels = new_panels();

    panels.open = HashMap::from([(1, false), (2, false)]);

    Panels::close_all_state(&mut panels);

    assert_eq!(panels.generation, 0);
}

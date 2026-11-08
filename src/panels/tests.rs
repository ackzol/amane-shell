use amane::*;

use crate::panels::{
    Panels,
    animation::{AnimationDirection, PanelAnimationConfig},
    animations::AnimationPreset,
};

use std::time::Duration;

fn create_panels() -> Panels {
    Panels::new()
}

fn configure_test_animation(panels: &mut Panels, id: usize) {
    Panels::configure_animation(
        panels,
        id,
        PanelAnimationConfig::new(AnimationPreset::FadeIn, Duration::from_millis(450)),
    );
}

#[test]
fn select_panel_opens_selected_panel() {
    let mut open = std::collections::HashMap::new();

    let closing = Panels::select_panel(&mut open, 1);

    assert!(closing.is_empty());
    assert_eq!(open.get(&1), Some(&false));
}

#[test]
fn select_panel_closes_other_open_panels() {
    let mut open = std::collections::HashMap::from([(1, true), (2, true), (3, false)]);

    let closing = Panels::select_panel(&mut open, 3);

    assert_eq!(closing.len(), 2);
    assert!(closing.contains(&1));
    assert!(closing.contains(&2));

    assert_eq!(open.get(&1), Some(&false));
    assert_eq!(open.get(&2), Some(&false));
    assert_eq!(open.get(&3), Some(&false));
}

#[test]
fn activate_opens_selected_panel() {
    let mut panels = create_panels();

    configure_test_animation(&mut panels, 1);

    Panels::activate(&mut panels, 1, "eDP-1");

    assert_eq!(panels.id, 1);
    assert_eq!(panels.monitor, Some("eDP-1".to_string()));
    assert_eq!(panels.open.get(&1), Some(&true));
    assert_eq!(panels.generation, 1);

    let motion = panels.motions.get(&1).unwrap();

    assert_eq!(motion.direction, AnimationDirection::In);
}

#[test]
fn activate_does_not_restart_already_open_panel() {
    let mut panels = create_panels();

    configure_test_animation(&mut panels, 1);

    Panels::activate(&mut panels, 1, "eDP-1");

    let generation = panels.generation;

    let original_motion = panels.motions.get(&1).unwrap();

    let original_direction = original_motion.direction;

    Panels::activate(&mut panels, 1, "eDP-1");

    assert_eq!(panels.generation, generation);
    assert_eq!(
        panels.motions.get(&1).unwrap().direction,
        original_direction
    );
}

#[test]
fn activate_switches_panels() {
    let mut panels = create_panels();

    configure_test_animation(&mut panels, 1);
    configure_test_animation(&mut panels, 2);

    Panels::activate(&mut panels, 1, "eDP-1");
    Panels::activate(&mut panels, 2, "eDP-1");

    assert_eq!(panels.open.get(&1), Some(&false));
    assert_eq!(panels.open.get(&2), Some(&true));

    assert_eq!(
        panels.motions.get(&1).unwrap().direction,
        AnimationDirection::Out
    );

    assert_eq!(
        panels.motions.get(&2).unwrap().direction,
        AnimationDirection::In
    );
}

#[test]
fn close_panel_starts_exit_animation() {
    let mut panels = create_panels();

    configure_test_animation(&mut panels, 1);

    Panels::activate(&mut panels, 1, "eDP-1");
    Panels::close_panel(&mut panels, 1);

    assert_eq!(panels.open.get(&1), Some(&false));

    let motion = panels.motions.get(&1).unwrap();

    assert_eq!(motion.direction, AnimationDirection::Out);
    assert!(motion.is_exiting());
}

#[test]
fn close_panel_without_open_panel_does_not_change_generation() {
    let mut panels = create_panels();

    Panels::close_panel(&mut panels, 1);

    assert_eq!(panels.generation, 0);
    assert!(!panels.motions.contains_key(&1));
}

#[test]
fn close_all_closes_every_open_panel() {
    let mut panels = create_panels();

    configure_test_animation(&mut panels, 1);
    configure_test_animation(&mut panels, 2);

    Panels::activate(&mut panels, 1, "eDP-1");

    // Simulate another open panel.
    panels.open.insert(2, true);

    Panels::close_all_state(&mut panels);

    assert_eq!(panels.open.get(&1), Some(&false));
    assert_eq!(panels.open.get(&2), Some(&false));

    assert_eq!(
        panels.motions.get(&1).unwrap().direction,
        AnimationDirection::Out
    );

    assert_eq!(
        panels.motions.get(&2).unwrap().direction,
        AnimationDirection::Out
    );

    assert_eq!(panels.generation, 2);
}

#[test]
fn close_all_without_open_panels_does_not_increment_generation() {
    let mut panels = create_panels();

    Panels::close_all_state(&mut panels);

    assert_eq!(panels.generation, 0);
    assert!(panels.open.is_empty());
    assert!(panels.motions.is_empty());
}

#[test]
fn animation_configuration_is_preserved() {
    let mut panels = create_panels();

    let config = PanelAnimationConfig::new(AnimationPreset::TiltInBR, Duration::from_millis(650));

    Panels::configure_animation(&mut panels, 1, config);

    let stored = Panels::animation_config(&panels, 1);

    assert_eq!(stored.preset, AnimationPreset::TiltInBR);
    assert_eq!(stored.duration, Duration::from_millis(650));
}

#[test]
fn default_animation_configuration_is_used() {
    let panels = create_panels();

    let config = Panels::animation_config(&panels, 99);

    assert_eq!(config.preset, AnimationPreset::TiltInTR);
    assert_eq!(config.duration, Duration::from_millis(650));
}

#[test]
fn close_panel_clears_armed_state() {
    let mut panels = create_panels();

    panels.id = 1;
    panels.armed = Some("system");

    Panels::close_panel(&mut panels, 1);

    assert_eq!(panels.armed, None);
}

#[test]
fn close_all_clears_armed_state() {
    let mut panels = create_panels();

    panels.armed = Some("system");

    Panels::close_all_state(&mut panels);

    assert_eq!(panels.armed, None);
}

#[test]
fn generation_increments_when_panel_changes() {
    let mut panels = create_panels();

    Panels::advance_generation(&mut panels);
    Panels::advance_generation(&mut panels);

    assert_eq!(panels.generation, 2);
}

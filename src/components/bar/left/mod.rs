// ~/.config/amane/src/components/bar/leftmod.rs

pub mod about;
pub mod system;
pub mod workspace;

use amane::{Monitor, Rectangle, Row};

use crate::bar::Bar;

use amane_panels::{
    Panels,
    animation::{AnimationFrame, PanelAnimationConfig},
    overlay::{Region, RegionMargin},
};

use about::About;
use system::System;
use workspace::Workspace;

pub const COMPONENT_GAP: f32 = 8.0;

pub const ABOUT_SIZE: (f32, f32) = (35.0, 35.0);
pub const WORKSPACE_SIZE: (f32, f32) = (120.0, 38.0);
pub const SYSTEM_SIZE: (f32, f32) = (35.0, 35.0);

const CONTENT_PADDING: RegionMargin = RegionMargin::uniform(0.0);

/// Identifies widgets in the left section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeftWidget {
    About,
    Workspace,
    System,
}

/// Left section geometry and widget construction.
pub struct LeftSection;

impl LeftSection {
    pub const fn new() -> Self {
        Self
    }

    pub fn positions(&self, parent: Region) -> [Region; 3] {
        parent
            .inset(CONTENT_PADDING)
            .horizontal_children(&[ABOUT_SIZE, WORKSPACE_SIZE, SYSTEM_SIZE], COMPONENT_GAP)
            .try_into()
            .expect("Expected exactly three widget regions")
    }

    /// Returns the expected region of a widget.
    pub fn position(&self, parent: Region, widget: LeftWidget) -> Region {
        let index = match widget {
            LeftWidget::About => 0,
            LeftWidget::Workspace => 1,
            LeftWidget::System => 2,
        };

        self.positions(parent)[index]
    }

    /// Returns widget positions relative to the bar.
    pub fn bar_positions(&self) -> [Region; 3] {
        self.positions(Bar::new().region())
    }

    /// Builds the left section.
    pub fn view(&self, monitor: &Monitor) -> Row {
        Row::new(vec![
            Box::new(About::new().view(monitor)),
            Box::new(Workspace::view(monitor)),
            Box::new(System::new().view(monitor)),
        ])
        .gap(COMPONENT_GAP)
    }
}

impl Default for LeftSection {
    fn default() -> Self {
        Self::new()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn test_parent() -> Region {
        Region::new(0.0, 0.0, 250.0, 38.0)
    }

    #[test]
    fn positions_have_expected_sizes() {
        let section = LeftSection::new();
        let regions = section.positions(test_parent());

        assert_eq!((regions[0].width, regions[0].height), ABOUT_SIZE);
        assert_eq!((regions[1].width, regions[1].height), WORKSPACE_SIZE);
        assert_eq!((regions[2].width, regions[2].height), SYSTEM_SIZE);
    }

    #[test]
    fn positions_follow_expected_order() {
        let section = LeftSection::new();
        let regions = section.positions(test_parent());

        assert!(regions[0].x < regions[1].x);
        assert!(regions[1].x < regions[2].x);
    }

    #[test]
    fn positions_respect_component_gap() {
        let section = LeftSection::new();
        let regions = section.positions(test_parent());

        let about_end = regions[0].x + regions[0].width;
        let workspace_end = regions[1].x + regions[1].width;

        assert_eq!(regions[1].x - about_end, COMPONENT_GAP);
        assert_eq!(regions[2].x - workspace_end, COMPONENT_GAP);
    }

    #[test]
    fn widget_positions_match_positions() {
        let section = LeftSection::new();
        let parent = test_parent();
        let regions = section.positions(parent);

        assert_eq!(section.position(parent, LeftWidget::About), regions[0]);
        assert_eq!(section.position(parent, LeftWidget::Workspace), regions[1]);
        assert_eq!(section.position(parent, LeftWidget::System), regions[2]);
    }
}

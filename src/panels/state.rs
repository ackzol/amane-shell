use std::{collections::HashMap, sync::OnceLock, time::Duration};

use amane::{Monitor, Service};

use super::animation::{PanelAnimation, PanelAnimationConfig};

const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);

static PRIMARY_OUTPUT: OnceLock<String> = OnceLock::new();

pub struct Panels {
    pub(super) id: usize,

    pub(super) open: HashMap<usize, bool>,

    pub(super) monitor: String,

    pub(super) armed: Option<&'static str>,

    pub(super) generation: u64,

    pub(super) motions: HashMap<usize, PanelAnimation>,

    pub(super) animation_configs: HashMap<usize, PanelAnimationConfig>,
}

impl Service for Panels {
    fn new() -> Self {
        Self {
            id: 0,
            open: HashMap::new(),
            monitor: String::new(),
            armed: None,
            generation: 0,
            motions: HashMap::new(),
            animation_configs: HashMap::new(),
        }
    }

    fn interval() -> Duration {
        SERVICE_INTERVAL
    }
}

impl Panels {
    pub fn is_open(id: usize) -> bool {
        Self::read().open.get(&id).copied().unwrap_or(false)
    }

    pub fn shown(id: usize, monitor: &Monitor) -> bool {
        let panels = Self::read();

        Self::is_visible_on(&panels, id, monitor)
    }

    pub fn generation() -> u64 {
        Self::read().generation
    }

    pub fn focused_output() -> String {
        PRIMARY_OUTPUT.get().cloned().unwrap_or_default()
    }

    pub fn set_primary_output(name: String) {
        let _ = PRIMARY_OUTPUT.set(name);
    }

    pub(super) fn is_visible_on(panels: &Self, id: usize, monitor: &Monitor) -> bool {
        let is_open = panels.open.get(&id).copied().unwrap_or(false);

        let is_exiting = panels
            .motions
            .get(&id)
            .is_some_and(|motion| motion.is_exiting() && !motion.is_finished());

        let matches_monitor = panels.monitor.is_empty() || panels.monitor == monitor.name;

        (is_open || is_exiting) && matches_monitor
    }
}

/// src/panels/state.rs
use std::{collections::HashMap, sync::OnceLock, time::Duration};

use amane::{Animation, Monitor, Service};

const SERVICE_INTERVAL: Duration = Duration::from_secs(3600);
pub(super) const PANEL_FADE_DURATION: Duration = Duration::from_millis(200);

static PRIMARY_OUTPUT: OnceLock<String> = OnceLock::new();

pub struct Panels {
    pub(super) id: usize,
    pub(super) open: HashMap<usize, bool>,
    pub(super) monitor: String,
    pub(super) armed: Option<&'static str>,
    pub(super) generation: u64,
    pub(super) fades: HashMap<usize, Animation>,
}

impl Service for Panels {
    fn new() -> Self {
        Self {
            id: 0,
            open: HashMap::new(),
            monitor: String::new(),
            armed: None,
            generation: 0,
            fades: HashMap::new(),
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
        let workspaces = amane::Workspaces::read();

        workspaces
            .list()
            .iter()
            .find(|workspace| workspace.focused())
            .and_then(|workspace| workspace.output())
            .map(str::to_owned)
            .or_else(|| PRIMARY_OUTPUT.get().cloned())
            .unwrap_or_default()
    }

    pub fn set_primary_output(name: String) -> Result<(), String> {
        PRIMARY_OUTPUT
            .set(name)
            .map_err(|_| "Primary output is already configured".to_owned())
    }

    pub(super) fn is_visible_on(panels: &Self, id: usize, monitor: &Monitor) -> bool {
        let is_open = panels.open.get(&id).copied().unwrap_or(false);

        let matches_monitor = panels.monitor.is_empty() || panels.monitor == monitor.name;

        is_open && matches_monitor
    }
}

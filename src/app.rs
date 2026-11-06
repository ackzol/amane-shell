
use std::error::Error;

use amane::App as AmaneApp;

use crate::{
    bar::Bar,
    components::{System, wallx::WallX},
    core::{
        config::parser,
        service::{ConfigService, ConfigWatcher},
    },
    panels::Panels,
    screenmask,
};

pub struct App;

impl App {
    pub fn new() -> Self {
        Self
    }

    pub fn load() -> Result<Self, Box<dyn Error>> {
        let config = parser::load_default()?;

        ConfigService::initialize(config)
            .map_err(|error| std::io::Error::other(error.to_string()))?;

        System::initialize();
        WallX::initialize();

        ConfigWatcher::start()?;

        Ok(Self::new())
    }

    pub fn run(self) {
        AmaneApp::new()
            .window_per_monitor(|monitor| Panels::catcher(monitor))
            .window_per_monitor(screenmask::view)
            .window_per_monitor(|monitor| Bar::new().view(monitor))
            .window_per_monitor(System::window)
            .window_per_monitor(WallX::window)
            .ipc("WallX", WallX::ipc)
            .run();
    }
}

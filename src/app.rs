
use std::{error::Error, path::PathBuf, sync::Arc};

use amane::App as AmaneApp;
use amane_core::logging::{Logging, error};
use amane_panels::Panels;
use amane_service::{
    config::{ConfigService, parser, watch::ConfigWatcher},
    db::DatabaseService,
};
use amane_theme::ShaderThemeType::WallPaper;
use amane_wallx::WallX;

use crate::{
    bar::Bar,
    components::{System, wally::WallX as Wally},
    screenmask,
};

pub struct App {
    wall: Arc<WallX>,
}

impl App {
    pub fn new(wall: Arc<WallX>) -> Self {
        Self { wall }
    }

    pub fn load() -> Result<Self, Box<dyn Error>> {
        let config = parser::load_default()?;
        ConfigService::initialize(config)
            .map_err(|error| std::io::Error::other(error.to_string()))?;

        let data_dir = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local/share"))
            })
            .ok_or("Unable to determine Amane data directory")?;

        let database_path = data_dir.join("amane/amane.redb");

        std::fs::create_dir_all(
            database_path
                .parent()
                .ok_or("Invalid database path")?,
        )?;

        let database = DatabaseService::open(database_path)?;
        let wall = Arc::new(WallX::initialize(database)?);

        System::initialize();
        Wally::initialize(wall.clone());
        
        ConfigWatcher::start(|| {
            System::initialize();
        })?;

        Ok(Self::new(wall))
    }

    pub fn run(self) {
        let _wall = self.wall;

        AmaneApp::new()
            .window_per_monitor(|monitor| Panels::catcher(monitor))
            .window_per_monitor(screenmask::view)
            .window_per_monitor(|monitor| Bar::new().view(monitor))
            .window_per_monitor(|monitor| Wally::background_window(monitor))
            .window_per_monitor(System::window)
            .window_per_monitor(Wally::window)
            .ipc("WallX", Wally::ipc)
            .run();
    }
}

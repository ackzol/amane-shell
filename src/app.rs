use std::{error::Error, path::PathBuf, sync::Arc};

use amane::App as AmaneApp;
use amane_panels::{PanelDetails, Panels};
use amane_service::{
    config::{ConfigService, parser, watch::ConfigWatcher},
    db::DatabaseService,
};
use amane_wallx::WallX as WallXBackend;

use crate::{
    bar::Bar,
    components::{About, System, wally::WallX as Wally},
    screenmask,
};

// --------------------------------------------------
// Application
// --------------------------------------------------

pub struct App {
    wall: Arc<WallXBackend>,
}

impl App {
    // --------------------------------------------------
    // Constructor
    // --------------------------------------------------

    pub fn new(wall: Arc<WallXBackend>) -> Self {
        Self { wall }
    }

    // --------------------------------------------------
    // Application Loading
    // --------------------------------------------------

    pub fn load() -> Result<Self, Box<dyn Error>> {
        Self::initialize_config()?;

        let database = Self::initialize_database()?;

        let wall = Arc::new(WallXBackend::initialize(database)?);

        Self::initialize_components(&wall)?;

        Self::initialize_watchers()?;

        Ok(Self::new(wall))
    }

    // --------------------------------------------------
    // Configuration
    // --------------------------------------------------

    fn initialize_config() -> Result<(), Box<dyn Error>> {
        let config = parser::load_default()?;

        ConfigService::initialize(config)
            .map_err(|error| std::io::Error::other(error.to_string()))?;

        Ok(())
    }

    // --------------------------------------------------
    // Data Directory
    // --------------------------------------------------

    fn data_directory() -> Result<PathBuf, Box<dyn Error>> {
        let directory = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
            .ok_or_else(|| std::io::Error::other("Unable to determine Amane data directory"))?;

        Ok(directory)
    }

    // --------------------------------------------------
    // Database
    // --------------------------------------------------

    fn initialize_database() -> Result<DatabaseService, Box<dyn Error>> {
        let database_path = Self::data_directory()?.join("amane").join("amane.redb");

        let parent = database_path
            .parent()
            .ok_or_else(|| std::io::Error::other("Invalid database path"))?;

        std::fs::create_dir_all(parent)?;

        DatabaseService::open(database_path).map_err(Into::into)
    }

    // --------------------------------------------------
    // Components
    // --------------------------------------------------

    fn initialize_components(wall: &Arc<WallXBackend>) -> Result<(), Box<dyn Error>> {
        // Initialize and register panels.
        // System::initialize() and About::initialize()
        // are responsible for their initial configuration.
        System::initialize();
        About::initialize();

        // Initialize and register WallX.
        Wally::initialize(wall.clone())
            .map_err(|_| std::io::Error::other("WallX backend has already been initialized"))?;

        // Configure WallX once.
        Wally::instance().configure();

        Ok(())
    }

    // --------------------------------------------------
    // Configuration Watchers
    // --------------------------------------------------

    fn initialize_watchers() -> Result<(), Box<dyn Error>> {
        ConfigWatcher::start(|| {
            // Reconfigure panels when configuration changes.
            System::instance().configure();
            About::instance().configure();
            Wally::instance().configure();
        })?;

        Ok(())
    }

    // --------------------------------------------------
    // Panel Information
    // --------------------------------------------------

    /// Formats all registered panels as a table.
    fn panel_list() -> String {
        let panels = Panels::list();

        if panels.is_empty() {
            return "No panels registered.".to_owned();
        }

        let headers = [
            "PANEL",
            "ID",
            "STATUS",
            "VERSION",
            "MONITOR",
            "MEMORY",
            "EXITING",
            "ANIMATION",
            "CONFIG",
        ];

        let rows: Vec<[String; 9]> = panels.iter().map(Self::panel_row).collect();

        let widths: Vec<usize> = headers
            .iter()
            .enumerate()
            .map(|(index, header)| {
                rows.iter()
                    .map(|row| row[index].len())
                    .fold(header.len(), usize::max)
            })
            .collect();

        let border = |left: char, middle: char, right: char| {
            let mut line = String::new();

            line.push(left);

            for (index, width) in widths.iter().enumerate() {
                line.push_str(&"─".repeat(width + 2));

                if index + 1 < widths.len() {
                    line.push(middle);
                }
            }

            line.push(right);
            line
        };

        let format_row = |values: &[String]| {
            let mut line = String::from("│");

            for (index, value) in values.iter().enumerate() {
                line.push_str(&format!(" {:<width$} │", value, width = widths[index]));
            }

            line
        };

        let mut output = String::new();

        output.push_str(&border('┌', '┬', '┐'));
        output.push('\n');

        output.push_str(&format_row(
            &headers
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>(),
        ));
        output.push('\n');

        output.push_str(&border('├', '┼', '┤'));
        output.push('\n');

        for row in &rows {
            output.push_str(&format_row(row));
            output.push('\n');
        }

        output.push_str(&border('└', '┴', '┘'));

        let active_count = panels.iter().filter(|panel| panel.is_open).count();

        output.push_str(&format!(
            "\n\nTotal Panels: {} | Open: {} | Closed: {}",
            panels.len(),
            active_count,
            panels.len() - active_count,
        ));

        output
    }

    /// Converts panel details into a table row.
    fn panel_row(panel: &PanelDetails) -> [String; 9] {
        [
            panel.name.clone(),
            panel.id.clone(),
            format!("{:?}", panel.status),
            panel.version.to_string(),
            panel.monitor.clone().unwrap_or_else(|| "-".into()),
            format!("{:?}", panel.memory),
            panel.is_exiting.to_string(),
            panel.has_animation.to_string(),
            panel.has_animation_config.to_string(),
        ]
    }

    // --------------------------------------------------
    // IPC
    // --------------------------------------------------

    /// Handles panel information IPC commands.
    fn panels_ipc(args: &[String]) -> String {
        match args.first().map(String::as_str) {
            Some("list") | Some("details") => Self::panel_list(),

            Some("active") => match Panels::active_details() {
                Some(panel) => {
                    format!("Active Panel: {} ({})", panel.name, panel.id)
                }
                None => "No active panel.".to_owned(),
            },

            None | Some("help") => "Usage:\n\
                 amane ipc call Panels list\n\
                 amane ipc call Panels active"
                .to_owned(),

            Some(command) => {
                format!(
                    "Unknown Panels command: {command}\n\
                     Usage: amane ipc call Panels list"
                )
            }
        }
    }

    // --------------------------------------------------
    // Application Runtime
    // --------------------------------------------------

    pub fn run(self) {
        // Keep the shared WallX backend alive.
        let _wall = self.wall;

        AmaneApp::new()
            // Panel event catcher
            .window_per_monitor(Panels::catcher)
            // Screen mask
            .window_per_monitor(screenmask::view)
            // Desktop bar
            .window_per_monitor(|monitor| Bar::new().view(monitor))
            // WallX desktop background
            .window_per_monitor(Wally::background_window)
            // System panel
            .window_per_monitor(System::window_callback)
            // About panel
            .window_per_monitor(About::window_callback)
            // WallX wallpaper browser
            .window_per_monitor(Wally::window_callback)
            // WallX IPC
            .ipc("WallX", Wally::ipc_callback)
            // Panels IPC
            .ipc("Panels", Self::panels_ipc)
            // Start application
            .run();
    }
}

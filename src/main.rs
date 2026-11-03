mod bar;
mod components;
mod overlay;
mod panels;
mod screenmask;
mod service;
mod settings;
mod theme;

use amane::*;

use crate::{bar::Bar, components::bar::system::System, panels::Panels};

fn main() {
    App::new()
        // Outside-click catcher
        .window_per_monitor(|monitor| Panels::catcher(monitor))
        // Screen mask
        .window_per_monitor(screenmask::view)
        // Main bar
        .window_per_monitor(|monitor| Bar::new().view(monitor))
        // System panel
        .window_per_monitor(System::window)
        .run();
}

mod bar;
mod components;
mod overlay;
mod panels;
mod screenmask;
mod theme;
mod settings;
mod service;

use crate::bar::Bar;
use crate::panels::system::System;
use amane::*;

fn main() {
    App::new()
        .window_per_monitor(|monitor| System::new().view(monitor))
        .window_per_monitor(screenmask::view)
        .window_per_monitor(|monitor| Bar::new().view(monitor))
        .run();
}
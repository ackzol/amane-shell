mod bar;
mod components;
mod theme;
mod screenmask;
mod panels;
use amane::*;
use crate::panels::quick_settings;

fn main() {
    App::new()
        .window_per_monitor(screenmask::view)
        .window_per_monitor(bar::view)
        .window_per_monitor(quick_settings::view)
        .run();
}

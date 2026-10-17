mod bar;
mod components;
mod overlay;
mod panels;
mod screenmask;
mod theme;
mod settings;
mod service;

use amane::*;

use crate::{
    bar::Bar,
    panels::Panel,
};

fn main() {
    App::new()
        .window_per_monitor(|monitor| {
            Panel::default()
                .view(monitor)
        })
        .window_per_monitor(screenmask::view)
        .window_per_monitor(|monitor| Bar::new().view(monitor))
        
        .run();
}
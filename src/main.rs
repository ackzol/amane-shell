mod bar;
mod components;
mod theme;
mod screenmask;

use amane::*;

fn main() {
    App::new()
        .window_per_monitor(screenmask::view)
        .window_per_monitor(bar::view)
        .run();
}

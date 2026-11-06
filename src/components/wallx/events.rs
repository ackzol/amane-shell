use rand::{Rng, RngExt};
use super::state::{WallXState, WallpaperEvent};

impl WallXState {
    pub fn handle(&mut self, event: WallpaperEvent) {
        let len = self.wallpapers.len();

        match event {
            WallpaperEvent::Close => {
                self.open = false;
            }

            WallpaperEvent::Next if len > 0 => {
                let current = self.selected.unwrap_or(0);
                self.selected = Some((current + 1) % len);
            }

            WallpaperEvent::Previous if len > 0 => {
                let current = self.selected.unwrap_or(0);
                self.selected = Some(if current == 0 { len - 1 } else { current - 1 });
            }

            WallpaperEvent::Select(index) if index < len => {
                self.selected = Some(index);
            }

            WallpaperEvent::Random if len > 0 => {
                self.selected = Some(rand::rng().random_range(0..len));
            }

            WallpaperEvent::Apply
            | WallpaperEvent::Next
            | WallpaperEvent::Previous
            | WallpaperEvent::Random
            | WallpaperEvent::Select(_) => {}
        }
    }
}

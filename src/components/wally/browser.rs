use amane::Service;
use std::time::Duration;

use amane_wallx::state::Wallpaper;
use super::state::WallX;

pub const WALLPAPERS_PER_PAGE: usize = 20;

#[derive(Debug, Clone, Default)]
pub struct WallpaperBrowser {
    pub page: usize,
    /// Search is intentionally scoped to the currently loaded page. The
    /// backend currently exposes paginated reads, not a repository-wide query.
    pub query: String,
}

impl Service for WallpaperBrowser {
    fn new() -> Self {
        Self::default()
    }

    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}

impl WallpaperBrowser {
    pub fn current_page() -> usize {
        Self::read().page
    }

    pub fn query() -> String {
        Self::read().query.clone()
    }

    pub fn set_query(query: String) {
        Self::write().query = query;
    }

    pub fn sync_page(page: usize) {
        Self::write().page = page;
    }

    pub fn filtered_wallpapers() -> Vec<Wallpaper> {
        let query = Self::query().trim().to_lowercase();
        let wallpapers = WallX::wallpapers();

        if query.is_empty() {
            return wallpapers;
        }

        wallpapers
            .into_iter()
            .filter(|wallpaper| {
                wallpaper.name.to_lowercase().contains(&query)
                    || wallpaper.extension.to_lowercase().contains(&query)
                    || wallpaper
                        .path
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&query)
            })
            .collect()
    }

    pub fn page_count(total: usize) -> usize {
        total.div_ceil(WALLPAPERS_PER_PAGE)
    }

    pub fn next() {
        let current = Self::current_page();
        let pages = Self::page_count(WallX::total());
        let next = current.saturating_add(1);

        if next >= pages {
            return;
        }

        if WallX::load_page(next) {
            Self::write().page = next;
        }
    }

    pub fn previous() {
        let current = Self::current_page();
        if current == 0 {
            return;
        }

        let previous = current - 1;
        if WallX::load_page(previous) {
            Self::write().page = previous;
        }
    }

    pub fn reset() {
        if WallX::load_page(0) {
            Self::write().page = 0;
        }
    }
}

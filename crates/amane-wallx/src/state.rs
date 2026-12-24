use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Metadata only. Never put decoded pixels, DynamicImage, texture handles or
/// thumbnail byte buffers in this type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Wallpaper {
    pub id: String,
    pub path: PathBuf,
    pub name: String,
    pub extension: String,
    pub size: u64,
    pub modified_at: u64,
    pub is_video: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WallpaperUsage {
    pub usage_count: u64,
    pub is_favorite: bool,
    pub last_used: u64,
    pub recent_score: f64,
}

/// Only the currently visible page is held in memory.
#[derive(Debug, Clone, Default)]
pub struct WallpaperState {
    pub current: Option<String>,
    pub selected: Option<String>,
    pub page: usize,
    pub page_size: usize,
    pub wallpapers: Vec<Wallpaper>,
    pub total: usize,
    pub loading: bool,
}

impl WallpaperState {
    pub fn set_current(&mut self, id: String) {
        self.current = Some(id);
    }
    pub fn set_selected(&mut self, id: String) {
        self.selected = Some(id);
    }
    pub fn clear_selection(&mut self) {
        self.selected = None;
    }

    pub fn set_page(
        &mut self,
        page: usize,
        page_size: usize,
        wallpapers: Vec<Wallpaper>,
        total: usize,
    ) {
        self.page = page;
        self.page_size = page_size.max(1);
        self.wallpapers = wallpapers;
        self.total = total;
    }
}

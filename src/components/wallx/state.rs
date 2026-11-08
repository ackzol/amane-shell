use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Wallpaper {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WallpaperDirection {
    #[default]
    Grid,
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallpaperEvent {
    Next,
    Previous,
    Select(usize),
    Apply,
    Random,
    Close,
}

#[derive(Debug, Default)]
pub struct WallXState {
    pub open: bool,
    pub direction: WallpaperDirection,
    pub wallpapers: Vec<Wallpaper>,
    pub selected: Option<usize>,
}
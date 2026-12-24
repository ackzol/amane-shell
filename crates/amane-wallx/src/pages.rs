use crate::Wallpaper;

pub const DEFAULT_PAGE_SIZE: usize = 20;

#[derive(Debug, Clone)]
pub struct WallpaperPage {
    pub items: Vec<Wallpaper>,
    pub page: usize,
    pub page_size: usize,
    pub total: usize,
    pub has_next: bool,
    pub has_previous: bool,
}

impl WallpaperPage {
    pub fn from_items(items: Vec<Wallpaper>, page: usize, page_size: usize, total: usize) -> Self {
        let page_size = page_size.max(1);
        Self {
            has_next: (page.saturating_add(1).saturating_mul(page_size)) < total,
            has_previous: page > 0,
            items,
            page,
            page_size,
            total,
        }
    }
}

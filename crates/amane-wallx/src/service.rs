use crate::{
    Wallpaper,
    pages::{DEFAULT_PAGE_SIZE, WallpaperPage},
    repository::{RepositoryError, WallpaperRepository},
    scan::{self, ScanError},
    state::WallpaperState,
    thumbnail::{ThumbnailConfig, ThumbnailError, ThumbnailManager},
};
use amane_service::{config::ConfigService, db::DatabaseService};
use std::{
    path::{Path, PathBuf},
    sync::RwLock,
};

#[derive(Debug, thiserror::Error)]
pub enum WallXError {
    #[error(transparent)]
    Scan(#[from] ScanError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
    #[error(transparent)]
    Thumbnail(#[from] ThumbnailError),
    #[error("State lock was poisoned")]
    StatePoisoned,
}

pub struct WallX {
    repository: WallpaperRepository,
    state: RwLock<WallpaperState>,
    thumbnails: ThumbnailManager,
}
impl WallX {
    pub fn initialize(database: DatabaseService) -> Result<Self, WallXError> {
        let repository = WallpaperRepository::new(database);
        let cache_dir = cache_directory();
        let thumbnails = ThumbnailManager::new(cache_dir, ThumbnailConfig::default())?;
        let instance = Self {
            repository,
            state: RwLock::new(WallpaperState::default()),
            thumbnails,
        };

        // One streaming metadata scan at startup. It never decodes image pixels
        // and only batches 128 small metadata records for each DB transaction.
        let wallpaper_dir = configured_wallpaper_directory();
        instance.refresh(&wallpaper_dir)?;
        Ok(instance)
    }

    pub fn repository(&self) -> &WallpaperRepository {
        &self.repository
    }
    pub fn total(&self) -> Result<usize, WallXError> {
        Ok(self.repository.count()?)
    }

    pub fn page(&self, page: usize, page_size: usize) -> Result<WallpaperPage, WallXError> {
        Ok(self.repository.get_page(page, page_size)?)
    }

    pub fn load_page(&self, page: usize, page_size: usize) -> Result<WallpaperPage, WallXError> {
        let result = self.repository.get_page(page, page_size)?;
        let mut state = self.state.write().map_err(|_| WallXError::StatePoisoned)?;
        state.set_page(
            result.page,
            result.page_size,
            result.items.clone(),
            result.total,
        );
        if state
            .selected
            .as_ref()
            .map_or(true, |id| !result.items.iter().any(|item| &item.id == id))
        {
            state.selected = result.items.first().map(|item| item.id.clone());
        }
        Ok(result)
    }

    pub fn state_snapshot(&self) -> Result<WallpaperState, WallXError> {
        self.state
            .read()
            .map(|state| state.clone())
            .map_err(|_| WallXError::StatePoisoned)
    }

    pub fn select(&self, id: &str) -> Result<bool, WallXError> {
        if self.repository.get_by_id(id)?.is_none() {
            return Ok(false);
        }
        let mut state = self.state.write().map_err(|_| WallXError::StatePoisoned)?;
        state.selected = Some(id.to_owned());
        Ok(true)
    }

    pub fn clear_selection(&self) -> Result<(), WallXError> {
        self.state
            .write()
            .map_err(|_| WallXError::StatePoisoned)?
            .selected = None;
        Ok(())
    }

    pub fn select_index(&self, index: usize) -> Result<bool, WallXError> {
        let id = {
            let state = self.state.read().map_err(|_| WallXError::StatePoisoned)?;
            match state.wallpapers.get(index) {
                Some(item) => item.id.clone(),
                None => return Ok(false),
            }
        };
        self.select(&id)
    }

    pub fn random(&self) -> Result<bool, WallXError> {
        let Some(wallpaper) = self.repository.random_wallpaper()? else {
            return Ok(false);
        };
        self.select(&wallpaper.id)
    }

    pub fn navigate(&self, forward: bool) -> Result<bool, WallXError> {
        let (selected, page, page_size, total, items) = {
            let state = self.state.read().map_err(|_| WallXError::StatePoisoned)?;
            (
                state.selected.clone(),
                state.page,
                state.page_size.max(1),
                state.total,
                state.wallpapers.clone(),
            )
        };
        if total == 0 {
            return Ok(false);
        }
        let position = selected
            .as_ref()
            .and_then(|id| items.iter().position(|item| &item.id == id))
            .unwrap_or(0);
        if forward && position + 1 < items.len() {
            return self.select(&items[position + 1].id);
        }
        if !forward && position > 0 {
            return self.select(&items[position - 1].id);
        }
        let target_page = if forward {
            if (page + 1) * page_size >= total {
                0
            } else {
                page + 1
            }
        } else if page == 0 {
            (total - 1) / page_size
        } else {
            page - 1
        };
        let result = self.load_page(target_page, page_size)?;
        let target = if forward {
            result.items.first()
        } else {
            result.items.last()
        };
        if let Some(item) = target {
            self.select(&item.id)
        } else {
            Ok(false)
        }
    }

    pub fn apply_selected(&self) -> Result<Option<Wallpaper>, WallXError> {
        let id = self
            .state
            .read()
            .map_err(|_| WallXError::StatePoisoned)?
            .selected
            .clone();
        match id {
            Some(id) => self.set_current(&id),
            None => Ok(None),
        }
    }

    pub fn selected(&self) -> Result<Option<Wallpaper>, WallXError> {
        let id = self
            .state
            .read()
            .map_err(|_| WallXError::StatePoisoned)?
            .selected
            .clone();
        match id {
            Some(id) => Ok(self.repository.get_by_id(&id)?),
            None => Ok(None),
        }
    }

    pub fn current(&self) -> Result<Option<Wallpaper>, WallXError> {
        let id = self
            .state
            .read()
            .map_err(|_| WallXError::StatePoisoned)?
            .current
            .clone();
        match id {
            Some(id) => Ok(self.repository.get_by_id(&id)?),
            None => Ok(None),
        }
    }

    pub fn set_current(&self, id: &str) -> Result<Option<Wallpaper>, WallXError> {
        let wallpaper = self.repository.get_by_id(id)?;
        if wallpaper.is_some() {
            self.state
                .write()
                .map_err(|_| WallXError::StatePoisoned)?
                .current = Some(id.to_owned());
        }
        
        Ok(wallpaper)
    }

    pub fn next_page(&self) -> Result<WallpaperPage, WallXError> {
        let state = self.state.read().map_err(|_| WallXError::StatePoisoned)?;
        let next = state.page.saturating_add(1);
        let size = if state.page_size == 0 {
            DEFAULT_PAGE_SIZE
        } else {
            state.page_size
        };
        drop(state);
        self.load_page(next, size)
    }

    pub fn previous_page(&self) -> Result<WallpaperPage, WallXError> {
        let state = self.state.read().map_err(|_| WallXError::StatePoisoned)?;
        let previous = state.page.saturating_sub(1);
        let size = if state.page_size == 0 {
            DEFAULT_PAGE_SIZE
        } else {
            state.page_size
        };
        drop(state);
        self.load_page(previous, size)
    }

    /// Streams metadata records into redb. It does not decode any images and
    /// does not retain a Vec containing the full collection.
    pub fn refresh(&self, directory: impl AsRef<Path>) -> Result<usize, WallXError> {
        let repository = self.repository.clone();
        let mut batch = Vec::with_capacity(128);
        let count = scan::scan_directory_with(directory, |wallpaper| {
            batch.push(wallpaper);
            if batch.len() >= 128 {
                repository
                    .save_wallpapers(&batch)
                    .map_err(|e| e.to_string())?;
                batch.clear();
            }
            Ok(())
        })?;
        if !batch.is_empty() {
            repository.save_wallpapers(&batch)?;
        }
        self.load_page(0, DEFAULT_PAGE_SIZE)?;
        Ok(count)
    }

    /// Returns a cached thumbnail path. Video records are intentionally skipped;
    /// a separate ffmpeg-based poster worker can be added without decoding all videos.
    pub fn thumbnail_path(&self, wallpaper: &Wallpaper) -> Result<Option<PathBuf>, WallXError> {
        if wallpaper.is_video {
            return Ok(None);
        }
        Ok(Some(self.thumbnails.get_or_generate(
            &wallpaper.id,
            &wallpaper.path,
            wallpaper.modified_at,
            wallpaper.size,
        )?))
    }

    pub fn cache_directory(&self) -> &Path {
        self.thumbnails.cache_dir()
    }
}

fn cache_directory() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(std::env::temp_dir)
        .join("amane/wallx/thumbnails")
}

/// Convenience for callers that still obtain the configured wallpaper path.
pub fn configured_wallpaper_directory() -> PathBuf {
    let config = ConfigService::load();
    amane_service::config::expand_path(&config.wallpaper.folder)
}

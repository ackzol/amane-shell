use amane_service::db::{DatabaseError, DatabaseService};
use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

use crate::{
    Wallpaper, WallpaperUsage,
    pages::{DEFAULT_PAGE_SIZE, WallpaperPage},
};

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error(transparent)]
    Database(#[from] DatabaseError),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Clone)]
pub struct WallpaperRepository {
    database: DatabaseService,
}

impl WallpaperRepository {
    pub fn new(database: DatabaseService) -> Self {
        Self { database }
    }
    fn key(category: &str, id: &str) -> String {
        format!("wallx:{category}:{id}")
    }
    fn wallpaper_prefix() -> &'static str {
        "wallx:wallpaper:"
    }

    fn save_value<T: Serialize>(
        &self,
        category: &str,
        id: &str,
        value: &T,
    ) -> Result<(), RepositoryError> {
        let key = Self::key(category, id);
        self.database.put(&key, &serde_json::to_vec(value)?)?;
        Ok(())
    }
    fn get_value<T: DeserializeOwned>(
        &self,
        category: &str,
        id: &str,
    ) -> Result<Option<T>, RepositoryError> {
        self.database
            .get(&Self::key(category, id))?
            .map(|v| serde_json::from_slice(&v))
            .transpose()
            .map_err(Into::into)
    }

    pub fn save_wallpaper(&self, wallpaper: &Wallpaper) -> Result<(), RepositoryError> {
        self.save_value("wallpaper", &wallpaper.id, wallpaper)
    }
    pub fn save_wallpapers(&self, wallpapers: &[Wallpaper]) -> Result<(), RepositoryError> {
        let entries = wallpapers
            .iter()
            .map(|wallpaper| {
                Ok((
                    Self::key("wallpaper", &wallpaper.id),
                    serde_json::to_vec(wallpaper)?,
                ))
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()?;
        self.database.put_many(&entries)?;
        Ok(())
    }
    pub fn get_wallpaper(&self, id: &str) -> Result<Option<Wallpaper>, RepositoryError> {
        self.get_value("wallpaper", id)
    }
    pub fn save_usage(&self, id: &str, usage: &WallpaperUsage) -> Result<(), RepositoryError> {
        self.save_value("usage", id, usage)
    }
    pub fn get_usage(&self, id: &str) -> Result<Option<WallpaperUsage>, RepositoryError> {
        self.get_value("usage", id)
    }
    pub fn remove_wallpaper(&self, id: &str) -> Result<(), RepositoryError> {
        self.database.remove(&Self::key("wallpaper", id))?;
        Ok(())
    }
    pub fn count(&self) -> Result<usize, RepositoryError> {
        Ok(self.database.count_prefix(Self::wallpaper_prefix())?)
    }
    pub fn get_page(
        &self,
        page: usize,
        page_size: usize,
    ) -> Result<WallpaperPage, RepositoryError> {
        let page_size = page_size.clamp(1, 100);
        let total = self.count()?;
        let offset = page.saturating_mul(page_size);
        let records = self
            .database
            .get_prefix_page(Self::wallpaper_prefix(), offset, page_size)?;
        let mut items = Vec::with_capacity(records.len());
        for (_, bytes) in records {
            items.push(serde_json::from_slice(&bytes)?);
        }
        Ok(WallpaperPage::from_items(items, page, page_size, total))
    }
    pub fn get_by_id(&self, id: &str) -> Result<Option<Wallpaper>, RepositoryError> {
        self.get_wallpaper(id)
    }
    pub fn first_page(&self) -> Result<WallpaperPage, RepositoryError> {
        self.get_page(0, DEFAULT_PAGE_SIZE)
    }
    pub fn random_wallpaper(&self) -> Result<Option<Wallpaper>, RepositoryError> {
        let total = self.count()?;
        if total == 0 {
            return Ok(None);
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let index = (nanos % total as u128) as usize;
        let records = self
            .database
            .get_prefix_page(Self::wallpaper_prefix(), index, 1)?;
        records
            .into_iter()
            .next()
            .map(|(_, bytes)| serde_json::from_slice(&bytes).map_err(Into::into))
            .transpose()
    }
}

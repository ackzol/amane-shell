use image::{ImageFormat, ImageReader, Limits};
use std::{
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Copy)]
pub struct ThumbnailConfig {
    pub width: u32,
    pub height: u32,
    /// Maximum allocation allowed by the image decoder for a single source.
    pub max_decode_bytes: u64,
}
impl Default for ThumbnailConfig {
    fn default() -> Self {
        Self {
            width: 200,
            height: 160,
            max_decode_bytes: 256 * 1024 * 1024,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ThumbnailError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
}

#[derive(Clone)]
pub struct ThumbnailManager {
    cache_dir: PathBuf,
    config: ThumbnailConfig,
}
impl ThumbnailManager {
    pub fn new(
        cache_dir: impl Into<PathBuf>,
        config: ThumbnailConfig,
    ) -> Result<Self, ThumbnailError> {
        let cache_dir = cache_dir.into();
        fs::create_dir_all(&cache_dir)?;
        Ok(Self { cache_dir, config })
    }

    /// Generate a thumbnail on demand. The decoded source image is local to this
    /// call and is dropped before returning. The returned value is a disk path,
    /// never a retained DynamicImage or pixel buffer.
    pub fn get_or_generate(
        &self,
        id: &str,
        source: &Path,
        modified_at: u64,
        size: u64,
    ) -> Result<PathBuf, ThumbnailError> {
        let key = cache_key(id, modified_at, size, self.config.width, self.config.height);
        let output = self.cache_dir.join(format!("{key}.png"));
        if output.is_file() {
            return Ok(output);
        }

        let mut reader = ImageReader::open(source)?;
        let mut limits = Limits::default();
        limits.max_alloc = Some(self.config.max_decode_bytes);
        reader.limits(limits);
        let decoded = reader.decode()?;
        let thumbnail = decoded.thumbnail(self.config.width, self.config.height);
        thumbnail.save_with_format(&output, ImageFormat::Png)?;
        drop(thumbnail);
        drop(decoded);
        Ok(output)
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }
}

fn cache_key(id: &str, modified_at: u64, size: u64, width: u32, height: u32) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut hasher);
    modified_at.hash(&mut hasher);
    size.hash(&mut hasher);
    width.hash(&mut hasher);
    height.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

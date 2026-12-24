use crate::Wallpaper;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const SUPPORTED_IMAGES: &[&str] = &["jpg", "jpeg", "png", "webp", "gif"];
const SUPPORTED_VIDEOS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi"];

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("Filesystem error: {0}")]
    Io(#[from] io::Error),
    #[error("Wallpaper callback failed: {0}")]
    Callback(String),
}

/// Streaming scanner. At most one Wallpaper metadata record is produced at a
/// time; it does not construct Vec<Wallpaper> for the whole library.
pub fn scan_directory_with<F>(
    directory: impl AsRef<Path>,
    mut on_wallpaper: F,
) -> Result<usize, ScanError>
where
    F: FnMut(Wallpaper) -> Result<(), String>,
{
    let directory = directory.as_ref();
    if !directory.is_dir() {
        return Ok(0);
    }
    let mut count = 0usize;
    scan_recursive(directory, &mut on_wallpaper, &mut count)?;
    Ok(count)
}

fn scan_recursive<F>(directory: &Path, callback: &mut F, count: &mut usize) -> Result<(), ScanError>
where
    F: FnMut(Wallpaper) -> Result<(), String>,
{
    for entry in fs::read_dir(directory)? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(value) => value,
            Err(_) => continue,
        };

        // Do not follow symlinks: this avoids loops and duplicate trees.
        if file_type.is_dir() {
            scan_recursive(&path, callback, count)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }

        let Some(extension) = path
            .extension()
            .and_then(|v| v.to_str())
            .map(str::to_ascii_lowercase)
        else {
            continue;
        };
        let is_image = SUPPORTED_IMAGES.contains(&extension.as_str());
        let is_video = SUPPORTED_VIDEOS.contains(&extension.as_str());
        if !is_image && !is_video {
            continue;
        }

        let metadata = match fs::metadata(&path) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let modified_at = metadata
            .modified()
            .unwrap_or(UNIX_EPOCH)
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let name = path
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or("Unknown")
            .to_owned();
        let wallpaper = Wallpaper {
            id: path.to_string_lossy().into_owned(),
            path: PathBuf::from(&path),
            name,
            extension,
            size: metadata.len(),
            modified_at,
            is_video,
        };
        callback(wallpaper).map_err(ScanError::Callback)?;
        *count = count.saturating_add(1);
    }
    Ok(())
}

/// Compatibility helper for tests/tools. Do not use this from the panel path.
pub fn scan_directory(directory: impl AsRef<Path>) -> Result<Vec<Wallpaper>, ScanError> {
    let mut wallpapers = Vec::new();
    scan_directory_with(directory, |wallpaper| {
        wallpapers.push(wallpaper);
        Ok(())
    })?;
    wallpapers.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    Ok(wallpapers)
}

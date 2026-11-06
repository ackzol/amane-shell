use std::{fs, path::Path};

use super::state::Wallpaper;

pub fn scan(directory: &Path) -> std::io::Result<Vec<Wallpaper>> {
    let mut wallpapers = Vec::new();

    for entry in fs::read_dir(directory)? {
        let path = entry?.path();

        if !path.is_file() {
            continue;
        }

        let supported = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| {
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "webp" | "bmp"
                )
            });

        if !supported {
            continue;
        }

        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("Wallpaper")
            .to_owned();

        wallpapers.push(Wallpaper {
            id: path.to_string_lossy().into_owned(),
            name,
            path,
        });
    }

    wallpapers.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(wallpapers)
}

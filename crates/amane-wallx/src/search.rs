use crate::Wallpaper;

pub fn search<'a>(wallpapers: &'a [Wallpaper], query: &str) -> Vec<&'a Wallpaper> {
    let query = query.trim().to_lowercase();

    if query.is_empty() {
        return wallpapers.iter().collect();
    }

    wallpapers
        .iter()
        .filter(|wallpaper| {
            wallpaper.name.to_lowercase().contains(&query)
                || wallpaper.extension.contains(&query)
                || wallpaper
                    .path
                    .to_string_lossy()
                    .to_lowercase()
                    .contains(&query)
        })
        .collect()
}

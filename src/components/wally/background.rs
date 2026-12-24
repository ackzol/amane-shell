use amane::{
    Image, Layer, LayerWindow, Monitor, Rectangle, Service, Zone,
};

use super::service::WallpaperSurface;

const WALLPAPER_BACKGROUND_NAMESPACE: &str = "amane-wallx-background";

/// Creates a per-monitor wallpaper background window.
pub fn window(monitor: &Monitor) -> LayerWindow {
    let path = WallpaperSurface::read().path.clone();

    let mut background = Rectangle::new()
        .width(monitor.width as f32)
        .height(monitor.height as f32)
        .fill("#000000");

    if let Some(path) = path.filter(|path| path.is_file()) {
        background = background.fill(Image::cover(path));
    }
    
    println!("{} , {}",monitor.width, monitor.height);
    
    LayerWindow::new()
        .width(monitor.width as f32)
        .height(monitor.height as f32)
        .space(Zone::Ignore)
        .layer(Layer::Background)
        .namespace(WALLPAPER_BACKGROUND_NAMESPACE)
        .child(background)
}
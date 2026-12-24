use amane::{Full, Image, Layer, LayerWindow, Monitor, Parent, Rectangle, Service};

use super::service::WallpaperSurface;

const WALLPAPER_BACKGROUND_NAMESPACE: &str = "amane-wallx-background";

/// A per-monitor background-layer surface. The wallpaper path is reactive:
/// WallpaperSurface::set() causes this window to redraw.
pub fn window(_: &Monitor) -> LayerWindow {
    let path = WallpaperSurface::read().path.clone();

    let mut background = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .fill("#000000");

    if let Some(path) = path.filter(|path| path.is_file()) {
        background = background.fill(Image::cover(path));
    }

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Background)
        .click_through()
        .namespace(WALLPAPER_BACKGROUND_NAMESPACE)
        .child(background)
}

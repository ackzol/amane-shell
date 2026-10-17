
use amane::{App, LayerWindow, Monitor};

pub trait IntoLayerWindows {
    fn into_layer_windows(self) -> Vec<LayerWindow>;
}

impl IntoLayerWindows for LayerWindow {
    fn into_layer_windows(self) -> Vec<LayerWindow> {
        vec![self]
    }
}

impl IntoLayerWindows for Vec<LayerWindow> {
    fn into_layer_windows(self) -> Vec<LayerWindow> {
        self
    }
}

pub trait AppExt {
    fn shell_window_per_monitor(
        self,
        callback: fn(&Monitor) -> LayerWindow,
    ) -> Self;
}

impl AppExt for App {
    fn shell_window_per_monitor(
        self,
        callback: fn(&Monitor) -> LayerWindow,
    ) -> Self {
        self.window_per_monitor(callback)
    }
}

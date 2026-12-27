use std::path::PathBuf;

use amane::Rectangle;

pub trait RectangleShaderExt {
    fn shader_file(self, path: impl Into<PathBuf>) -> Self;

    fn shader_opacity(self, opacity: f32) -> Self;
}

impl RectangleShaderExt for Rectangle {
    fn shader_file(self, path: impl Into<PathBuf>) -> Self {
        self.shader(path.into().to_string_lossy().into_owned())
    }

    fn shader_opacity(self, opacity: f32) -> Self {
        self.opacity(opacity.clamp(0.0, 1.0))
    }
}

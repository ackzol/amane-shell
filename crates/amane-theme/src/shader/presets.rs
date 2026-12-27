use std::path::PathBuf;

use super::source::ShaderSource;

pub const GLASS_VALUES: [[f32; 4]; 7] = [
    [0.08, 0.08, 0.10, 0.55],
    [0.65, 0.75, 1.00, 0.35],
    [0.80, 0.90, 1.00, 0.20],
    [1.00, 1.00, 1.00, 0.35],
    [0.75, 0.85, 1.00, 0.25],
    [0.08, 0.015, 0.0, 0.0],
    [2.0, 0.8, 0.15, 8.0],
];

pub fn glass() -> ShaderSource {
    ShaderSource::File(PathBuf::from(
        "/home/part/Program-Files/amane/crates/amane-theme/src/shader/glass.wgsl",
    ))
}

pub fn blur() -> ShaderSource {
    ShaderSource::File(PathBuf::from("shaders/blur.wgsl"))
}

pub fn wave() -> ShaderSource {
    ShaderSource::File(PathBuf::from("shaders/wave.wgsl"))
}
